use crate::checks;
use crate::finding::Finding;
use crate::lang::{self, N, ParsedFile, Tree};
use std::collections::HashMap;
use std::path::Path;

const MARKER: &str = "oml-ignore:";

/// One check named by one comment, and the line the comment is on.
pub struct Directive {
    pub line: usize,
    pub id: String,
    /// The comment follows code on its line, so it speaks of that line only.
    pub trailing: bool,
}

impl Directive {
    /// The comment is about the `unused-ignore` check itself, so it cannot excuse its own report.
    fn names_unused_ignore(&self) -> bool {
        lang::base_check(&self.id) == "unused-ignore"
    }
}

/// The directives of each file, by path.
pub type Directives<'f> = HashMap<&'f Path, Vec<Directive>>;

/// The checks a comment line names: `oml-ignore: global-state, nested-if -- the reason`.
/// The marker must open the comment, so a comment that only talks about it names nothing.
fn named_on(comment_line: &str) -> Vec<String> {
    let body = comment_line.trim_start_matches(|c: char| "#/*!".contains(c) || c.is_whitespace());

    match body.strip_prefix(MARKER) {
        None => Vec::new(),
        Some(rest) => rest
            .split(|c: char| c == ',' || c.is_whitespace())
            .take_while(|word| *word != "--")
            .map(|word| word.trim_end_matches("*/"))
            .filter(|word| !word.is_empty())
            .map(String::from)
            .collect(),
    }
}

/// The directives in the comments of a file. Only comment nodes count, so a string that holds the marker names nothing.
/// A file that does not mention the marker has none, and is not walked.
pub fn directives_in(file: &ParsedFile, tree: &Tree) -> Vec<Directive> {
    let lines: Vec<&str> = file.source.lines().collect();
    let mut found = Vec::new();

    if file.source.contains(MARKER) {
        lang::walk(tree.root(), |node| {
            let is_comment = node.kind().contains("comment");

            if is_comment {
                found.extend(comment_directives(node, &lines));
            }
            !is_comment
        });
    }
    found
}

/// The directives of one comment node. One that follows code on its line speaks of that line only.
fn comment_directives(node: &N, lines: &[&str]) -> Vec<Directive> {
    let text = node.text();
    let first = node.start_pos().line() + 1;
    let head = text.lines().next().unwrap_or("").trim();
    let own_line = lines
        .get(first - 1)
        .is_some_and(|line| line.trim_start().starts_with(head));

    text.lines()
        .enumerate()
        .flat_map(|(i, line)| {
            named_on(line).into_iter().map(move |id| Directive {
                line: first + i,
                id,
                trailing: !own_line,
            })
        })
        .collect()
}

/// Shared by the suppression and by the unused-ignore check.
fn covers(directive: &Directive, finding: &Finding) -> bool {
    let about_itself = directive.names_unused_ignore() && finding.check == "unused-ignore";
    let own_line = directive.line == finding.line && !about_itself;

    own_line || (!directive.trailing && directive.line + 1 == finding.line)
}

/// A finding is suppressed by a comment on its own line or on the line above it.
pub fn is_suppressed(directives: &Directives, finding: &Finding) -> bool {
    directives.get(finding.path.as_path()).is_some_and(|list| {
        list.iter()
            .any(|d| covers(d, finding) && finding.is_named_in(std::slice::from_ref(&d.id)))
    })
}

/// `findings` and one `unused-ignore` finding for each comment that names no check, or finds nothing.
/// A check in `disabled` is not judged: its comment is not wrong, only idle.
pub fn with_unused(
    directives: &Directives,
    mut findings: Vec<Finding>,
    disabled: &[String],
) -> Vec<Finding> {
    let plain = unused_among(directives, &findings, disabled, false);
    findings.extend(plain);
    if directives
        .values()
        .flatten()
        .any(Directive::names_unused_ignore)
    {
        let about_unused = unused_among(directives, &findings, disabled, true);
        findings.extend(about_unused);
    }
    findings
}

/// The `unused-ignore` findings of the comments that name `unused-ignore` (`meta`) or any other check.
/// The first group is judged before the second, so a comment can silence the report of a stale one.
fn unused_among(
    directives: &Directives,
    findings: &[Finding],
    disabled: &[String],
    meta: bool,
) -> Vec<Finding> {
    let mut by_path: HashMap<&Path, Vec<&Finding>> = HashMap::new();
    for finding in findings {
        by_path
            .entry(finding.path.as_path())
            .or_default()
            .push(finding);
    }
    directives
        .iter()
        .flat_map(|(path, list)| list.iter().map(move |d| (*path, d)))
        .filter(|(_, d)| d.names_unused_ignore() == meta)
        .filter_map(|(path, d)| {
            let here = by_path.get(path).map_or(&[][..], |v| v.as_slice());

            problem(here, disabled, d)
                .map(|message| Finding::at(path, d.line, "unused-ignore", message))
        })
        .collect()
}

/// Why a comment is wrong: it names no check, or finds nothing. None when it is right, or its check is off.
fn problem(findings: &[&Finding], disabled: &[String], directive: &Directive) -> Option<String> {
    let id = directive.id.as_str();
    let base = lang::base_check(id);
    let known = checks::find(base).is_some();
    let idle = disabled.iter().any(|d| d == id || d == base);
    let used = findings
        .iter()
        .any(|f| covers(directive, f) && f.is_named_in(std::slice::from_ref(&directive.id)));

    match (known, idle, used) {
        (false, _, _) => Some(format!("`{id}` is not a check. See `oml explain`.")),
        (true, false, false) => Some(format!(
            "`{id}` finds nothing on this line or the next. Remove the comment."
        )),
        _ => None,
    }
}
