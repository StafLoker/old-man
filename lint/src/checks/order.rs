//! `file-order`: constants and attributes first, public members before private ones.

use crate::finding::Finding;
use crate::lang::{N, Order, ParsedFile, Tree, function_name, members, walk};

pub const FILE_ORDER: &str = "file-order";

pub const CHECKS: [&str; 1] = [FILE_ORDER];

pub fn check(file: &ParsedFile, root: &Tree) -> Vec<Finding> {
    let spec = file.language.order;
    let mut out = Vec::new();

    walk(root.root(), |n| {
        if spec.containers().contains(&n.kind().as_ref()) {
            out.extend(misplaced(file, spec, n));
        }
        true
    });
    out
}

/// Constants and globals are read only at the top of a file and attributes only in a class; a public function
/// after a private one is reported once per container, at the first.
fn misplaced(file: &ParsedFile, spec: &dyn Order, container: &N) -> Vec<Finding> {
    let items: Vec<Item> = unwrapped(spec, container)
        .into_iter()
        .map(|member| Item {
            def: member
                .field("definition")
                .or_else(|| member.field("declaration"))
                .unwrap_or_else(|| member.clone()),
            member,
        })
        .collect();
    let mut out = Vec::new();

    if container.parent().is_none() || spec.scopes().contains(&container.kind().as_ref()) {
        out.extend(late_top_data(file, &items));
    } else {
        out.extend(late_data(
            file,
            &items,
            |def| spec.is_field(def),
            "this attribute is declared after a method. Put the attributes at the top of the class.",
        ));
    }
    out.extend(late_public(file, spec, &items));
    out
}

/// The members `holder` holds, in its `body` when it has one (a class, a namespace), with every
/// wrapper (an `#ifdef`, `extern "C"`) replaced by what it holds.
fn unwrapped<'r>(spec: &dyn Order, holder: &N<'r>) -> Vec<N<'r>> {
    let body = holder.field("body").unwrap_or_else(|| holder.clone());

    members(&body)
        .into_iter()
        .flat_map(|node| {
            if spec.wrappers().contains(&node.kind().as_ref()) {
                unwrapped(spec, &node)
            } else {
                vec![node]
            }
        })
        .collect()
}

/// A member of a container and the definition it holds: they differ when a decorator wraps it.
/// A finding sits on the member, so a comment above the decorator reaches it.
struct Item<'r> {
    member: N<'r>,
    def: N<'r>,
}

/// Constants, then global variables, then everything else.
fn late_top_data(file: &ParsedFile, items: &[Item]) -> Vec<Finding> {
    let spec = file.language.order;
    let mut above = Vec::new();
    let mut after_definition = false;
    let mut after_global = false;
    let mut out = Vec::new();

    for item in items {
        let def = &item.def;

        if spec.is_function(def) || spec.is_definition(def) {
            after_definition = true;
            above.extend(defined_name(def));
        } else {
            let constant = spec.is_constant(def);
            let global = spec.is_global(def);
            let message = match (constant, global) {
                (true, _) if after_definition => Some(
                    "this constant is declared too late. Put the constants at the top of the file.",
                ),
                (_, true) if after_definition => Some(
                    "this global variable is declared too late. Put it at the top of the file, below the constants.",
                ),
                (true, _) if after_global => {
                    Some("this constant comes after a global variable. Put the constants first.")
                }
                _ => None,
            };

            after_global = after_global || global;
            if let Some(message) = message
                && !spec.stays(def, &above)
            {
                out.push(finding(file, item, message));
            }
        }
    }
    out
}

/// The name a definition gives: its own, or that of the declarator or spec it holds.
fn defined_name(def: &N) -> Option<String> {
    def.field("name")
        .or_else(|| def.field("declarator"))
        .or_else(|| def.children().find_map(|child| child.field("name")))
        .or_else(|| {
            def.children()
                .find(|c| matches!(c.kind().as_ref(), "type_identifier" | "simple_identifier"))
        })
        .map(|name| name.text().to_string())
}

fn finding(file: &ParsedFile, item: &Item, message: &str) -> Finding {
    let text = item.def.text();
    let head = text.lines().next().unwrap_or("").trim();

    Finding::new(file, &item.member, FILE_ORDER, message.into()).about(head)
}

fn late_data(
    file: &ParsedFile,
    items: &[Item],
    is_data: impl Fn(&N) -> bool,
    message: &str,
) -> Vec<Finding> {
    items
        .iter()
        .skip_while(|item| !file.language.order.is_function(&item.def))
        .filter(|item| is_data(&item.def))
        .map(|item| finding(file, item, message))
        .collect()
}

fn late_public(file: &ParsedFile, spec: &dyn Order, items: &[Item]) -> Option<Finding> {
    let mut functions = items.iter().filter(|item| spec.is_function(&item.def));
    let private = functions.find(|item| spec.is_private(&item.def))?;
    let late = functions.find(|item| !spec.is_private(&item.def))?;
    let name = function_name(&late.def, file.language.spec.name_kinds);

    Some(
        Finding::new(
            file,
            &late.member,
            FILE_ORDER,
            format!(
                "`{name}` is public and comes after the private `{}`. Put the public members first, then the private ones in the order they are used.",
                function_name(&private.def, file.language.spec.name_kinds)
            ),
        )
        .about(&name),
    )
}
