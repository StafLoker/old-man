use crate::finding::Finding;
use crate::lang::{LangSpec, N, ParsedFile, function_name, walk};
use ast_grep_language::SupportLang;
use rayon::prelude::*;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::collections::hash_map::{DefaultHasher, Entry};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

const NAMED_COPIES: usize = 4;

/// A hash of a piece of structure and how many times it occurs.
type Print = (u64, usize);

/// The structure of one function, reduced to hashes and how often each one occurs, so a long
/// function and a short one made of the same statement do not look alike.
pub struct FunctionPrint {
    path: PathBuf,
    line: usize,
    name: String,
    lang: SupportLang,
    /// Hash and count, sorted by hash, so two functions compare by one pass over both.
    prints: Vec<Print>,
    size: usize,
}

pub fn fingerprints(file: &ParsedFile, functions: &[N], min_lines: usize) -> Vec<FunctionPrint> {
    let mut found: Vec<FunctionPrint> = functions
        .iter()
        .filter(|func| func.end_pos().line() + 1 - func.start_pos().line() >= min_lines)
        .filter_map(|func| {
            let name = function_name(func);

            (name != "<anonymous>").then(|| {
                let mut prints: Vec<Print> =
                    prints_of(func, &file.language.spec).into_iter().collect();

                prints.sort_unstable();

                FunctionPrint {
                    path: file.path.clone(),
                    line: func.start_pos().line() + 1,
                    name,
                    lang: file.language.lang,
                    size: prints.iter().map(|(_, n)| n).sum(),
                    prints,
                }
            })
        })
        .collect();

    found.sort_by_key(|f| f.line);
    found
}

/// Functions that are near copies of each other form a group. Each group is reported once,
/// at its first function, and the message names the others.
pub fn compare(functions: &[FunctionPrint], threshold: f64) -> Vec<Finding> {
    let pairs = close_pairs(functions, threshold);
    let first_of = group_firsts(functions.len(), &pairs);

    (0..functions.len())
        .filter(|&k| first_of[k] == k)
        .filter_map(|first| {
            let copies: Vec<usize> = (first + 1..functions.len())
                .filter(|&m| first_of[m] == first)
                .collect();
            let lowest = pairs
                .iter()
                .filter(|(i, _, _)| first_of[*i] == first)
                .map(|(_, _, score)| *score)
                .fold(1.0, f64::min);

            (!copies.is_empty()).then(|| report(functions, first, &copies, lowest))
        })
        .collect()
}

/// Every pair of functions of the same language that is at least `threshold` alike, as (earlier, later, score).
/// Twins are compared once, through their first. Within a language, sorted by size, a function is
/// compared only with the ones close enough in size to reach the threshold. Each function is its own task.
fn close_pairs(functions: &[FunctionPrint], threshold: f64) -> Vec<(usize, usize, f64)> {
    let (firsts, mut found) = twins(functions);
    let groups = by_language_and_size(functions, firsts);
    let tasks: Vec<(&[usize], usize)> = groups
        .iter()
        .flat_map(|group| (0..group.len()).map(move |at| (group.as_slice(), at)))
        .collect();

    found.par_extend(
        tasks
            .par_iter()
            .flat_map_iter(|&(group, at)| alike_after(functions, group, at, threshold)),
    );
    found.sort_by_key(|&(earlier, later, _)| (earlier, later));
    found
}

/// The functions grouped by language, each group from the smallest to the biggest.
fn by_language_and_size(functions: &[FunctionPrint], firsts: Vec<usize>) -> Vec<Vec<usize>> {
    let mut by_lang: HashMap<SupportLang, Vec<usize>> = HashMap::new();

    for k in firsts {
        by_lang.entry(functions[k].lang).or_default().push(k);
    }
    by_lang
        .into_values()
        .map(|mut group| {
            group.sort_by_key(|&k| functions[k].size);
            group
        })
        .collect()
}

/// The pairs of `group[at]` with the bigger functions after it that still reach the threshold in size and score.
fn alike_after(
    functions: &[FunctionPrint],
    group: &[usize],
    at: usize,
    threshold: f64,
) -> Vec<(usize, usize, f64)> {
    let small = group[at];

    group[at + 1..]
        .iter()
        .take_while(|&&big| could_match(&functions[small], &functions[big], threshold))
        .filter_map(|&big| {
            let (earlier, later) = (small.min(big), small.max(big));
            let score = similarity(&functions[earlier], &functions[later]);

            (score >= threshold).then_some((earlier, later, score))
        })
        .collect()
}

/// Functions of one language with the same prints are twins: the first of each set goes on to be compared,
/// and the others join it at once with a score of 1, so a hundred copies cost a hundred steps, not ten thousand.
fn twins(functions: &[FunctionPrint]) -> (Vec<usize>, Vec<(usize, usize, f64)>) {
    let mut seen: HashMap<(SupportLang, &[Print]), usize> = HashMap::new();
    let mut firsts = Vec::new();
    let mut joined = Vec::new();

    for (k, func) in functions.iter().enumerate() {
        match seen.entry((func.lang, func.prints.as_slice())) {
            Entry::Occupied(first) if func.size > 0 => joined.push((*first.get(), k, 1.0)),
            Entry::Occupied(_) => firsts.push(k),
            Entry::Vacant(slot) => {
                slot.insert(k);
                firsts.push(k);
            }
        }
    }
    (firsts, joined)
}

/// Two functions whose sizes differ too much cannot reach the threshold, so they are not compared.
fn could_match(a: &FunctionPrint, b: &FunctionPrint, threshold: f64) -> bool {
    let (small, big) = (a.size.min(b.size), a.size.max(b.size));

    big > 0 && small as f64 / big as f64 >= threshold
}

/// For each function, the index of the first function of its group (itself when it is first or alone).
fn group_firsts(count: usize, pairs: &[(usize, usize, f64)]) -> Vec<usize> {
    let mut parent: Vec<usize> = (0..count).collect();

    for &(earlier, later, _) in pairs {
        let (a, b) = (first_in(&parent, earlier), first_in(&parent, later));
        parent[a.max(b)] = a.min(b);
    }
    (0..count).map(|k| first_in(&parent, k)).collect()
}

fn first_in(parent: &[usize], start: usize) -> usize {
    let mut at = start;

    while parent[at] != at {
        at = parent[at];
    }
    at
}

fn report(functions: &[FunctionPrint], first: usize, copies: &[usize], lowest: f64) -> Finding {
    let place = |k: &usize| {
        let f = &functions[*k];
        format!("`{}` ({}:{})", f.name, f.path.display(), f.line)
    };
    let named: Vec<String> = copies.iter().take(NAMED_COPIES).map(place).collect();
    let more = copies.len().saturating_sub(NAMED_COPIES);
    let first = &functions[first];
    let head = format!(
        "`{}` has {} near copies, at least {:.0}% the same: {}",
        first.name,
        copies.len(),
        lowest * 100.0,
        named.join(", ")
    );
    let message = match (copies.len(), more) {
        (1, _) => format!(
            "`{}` and {} are {:.0}% structurally the same. Keep one.",
            first.name,
            named[0],
            lowest * 100.0
        ),
        (_, 0) => format!("{head}. Keep one."),
        _ => format!("{head} and {more} more. Keep one."),
    };

    Finding::at(&first.path, first.line, "duplication", message).about(&first.name)
}

fn hash_of<T: Hash>(parts: T) -> u64 {
    let mut hasher = DefaultHasher::new();
    parts.hash(&mut hasher);
    hasher.finish()
}

/// Kinds of the node and its two ancestors, plus the name of what a call calls:
/// names of locals and literals fall away, called functions stay.
fn prints_of(func: &N, spec: &LangSpec) -> HashMap<u64, usize> {
    let mut prints = HashMap::new();

    walk(func.clone(), |n| {
        let kind = n.kind_id();
        let parent = n.parent();
        let parent_kind = parent.as_ref().map_or(0, |p| p.kind_id());
        let grand_kind = parent.and_then(|p| p.parent()).map_or(0, |g| g.kind_id());

        if n.is_named() {
            *prints.entry(hash_of((parent_kind, kind))).or_default() += 1;
            *prints
                .entry(hash_of((grand_kind, parent_kind, kind)))
                .or_default() += 1;
        }
        if spec.calls.contains(&n.kind().as_ref()) {
            let callee = n
                .field("function")
                .or_else(|| n.field("name"))
                .or_else(|| n.children().next());
            *prints
                .entry(hash_of((
                    "call",
                    callee.map(|c| c.text().to_string()).unwrap_or_default(),
                )))
                .or_default() += 1;
        }
        true
    });
    prints
}

/// Weighted Jaccard: for each hash, the smaller count over the larger, summed.
fn similarity(a: &FunctionPrint, b: &FunctionPrint) -> f64 {
    let (mut i, mut j, mut shared) = (0, 0, 0);

    while i < a.prints.len() && j < b.prints.len() {
        match a.prints[i].0.cmp(&b.prints[j].0) {
            Ordering::Less => i += 1,
            Ordering::Greater => j += 1,
            Ordering::Equal => {
                shared += a.prints[i].1.min(b.prints[j].1);
                i += 1;
                j += 1;
            }
        }
    }
    match a.size + b.size - shared {
        0 => 0.0,
        all => shared as f64 / all as f64,
    }
}
