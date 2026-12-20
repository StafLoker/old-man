use crate::finding::Finding;
use crate::lang::{N, ParsedFile, ShapeSpec, function_name, members, walk};

/// Kinds of the node that is a plain name, in the grammars that have a shape.
const NAMES: [&str; 4] = [
    "identifier",
    "simple_identifier",
    "shorthand_property_identifier",
    "shorthand_property_identifier_pattern",
];

/// The ids of the checks this file reports, for `disable` in the config.
pub const CHECKS: [&str; 2] = ["single-use-variable", "declare-at-top"];

pub const DEFAULT_MAX_LOCALS: usize = 3;

/// The shape checks of the functions of a file: `single-use-variable`, and `declare-at-top` where the language declares locals first.
pub fn check(file: &ParsedFile, functions: &[N], max_locals: usize) -> Vec<Finding> {
    let shape = &file.language.shape;
    let mut out = Vec::new();

    for func in functions {
        let lists = own_lists(func, shape, file.language.spec.functions);
        out.extend(single_use_variables(file, func, &lists, shape));
        let body = lists
            .iter()
            .min_by_key(|l| l.start_pos().line())
            .map(members)
            .unwrap_or_default();
        if shape.declare_first {
            let name = function_name(func);

            out.extend(
                late_declaration(&name, &body, shape, max_locals).map(|(decl, message)| {
                    Finding::new(file, &decl, "declare-at-top", message).about(&name)
                }),
            );
        }
    }
    out
}

/// The statement lists of a function, without those of functions nested inside it.
fn own_lists<'r>(func: &N<'r>, shape: &ShapeSpec, nested: &[&str]) -> Vec<N<'r>> {
    let mut found = Vec::new();

    for child in func.children() {
        walk(child, |n| {
            if shape.lists.contains(&n.kind().as_ref()) {
                found.push(n.clone());
            }
            !nested.contains(&n.kind().as_ref())
        });
    }
    found
}

/// A variable written once and read once, in the next statement: it only delays the expression.
fn single_use_variables(
    file: &ParsedFile,
    func: &N,
    lists: &[N],
    shape: &ShapeSpec,
) -> Vec<Finding> {
    let mut out = Vec::new();

    for list in lists {
        for pair in members(list).windows(2) {
            if let Some(name) = single_use_name(func, pair, shape) {
                out.push(
                    Finding::new(
                        file,
                        &pair[0],
                        "single-use-variable",
                        format!("`{name}` is written once and read once, in the next statement. Use the expression there; keep the name only if it says something the expression does not."),
                    )
                    .about(&name),
                );
            }
        }
    }
    out
}

/// The name `decl` binds when `next` only hands it on and nothing else reads it in the function.
fn single_use_name(func: &N, pair: &[N], shape: &ShapeSpec) -> Option<String> {
    let (decl, next) = (&pair[0], &pair[1]);
    let (name, value) = binding(decl).filter(|_| shape.locals.contains(&decl.kind().as_ref()))?;
    let candidate = hands_on(next, &name) && !names_a_value(&value);

    candidate
        .then(|| reads_of(func, &name))
        .filter(|reads| {
            reads.len() == 2 && decl.range().contains(&reads[0]) && next.range().contains(&reads[1])
        })
        .map(|_| name)
}

// Used by the holder search, the binding and the assignments.
// oml-ignore: one-line-function
fn is_equals(token: &N) -> bool {
    !token.is_named() && ["=", ":="].contains(&token.kind().as_ref())
}

// Used by `only_child`, the holder search and `name_of`.
// oml-ignore: one-line-function
fn named_children<'r>(node: &N<'r>) -> Vec<N<'r>> {
    node.children().filter(|c| c.is_named()).collect()
}

/// The only named child of `node`, if it has exactly one.
fn only_child<'r>(node: &N<'r>) -> Option<N<'r>> {
    match named_children(node).as_slice() {
        [only] => Some(only.clone()),
        _ => None,
    }
}

/// The node the declaration holds its `name = value` in: the declaration, or one of its children
/// (a `variable_declarator`, a `var_spec`). A call such as `f(a = 1)` is deeper, so it is not one.
fn holders<'r>(decl: &N<'r>) -> Vec<N<'r>> {
    let mut level = vec![decl.clone()];
    let mut holding = Vec::new();
    let mut depth = 0;

    while holding.is_empty() && depth < 3 {
        holding = level
            .iter()
            .filter(|n| n.children().any(|c| is_equals(&c)))
            .cloned()
            .collect();
        level = level.iter().flat_map(named_children).collect();
        depth += 1;
    }
    holding
}

/// The name a declaration binds and the node of its value, when it is one plain `name = value`.
fn binding<'r>(decl: &N<'r>) -> Option<(String, N<'r>)> {
    let found = holders(decl);
    let [holder] = found.as_slice() else {
        return None;
    };
    let before: Vec<N<'r>> = holder.children().take_while(|c| !is_equals(c)).collect();
    let after: Vec<N<'r>> = holder
        .children()
        .skip_while(|c| !is_equals(c))
        .skip(1)
        .collect();
    let target = ["left", "name", "pattern", "declarator"]
        .iter()
        .find_map(|field| holder.field(field))
        .or_else(|| before.into_iter().rev().find(|c| c.is_named()))?;
    let value = ["right", "value"]
        .iter()
        .find_map(|field| holder.field(field))
        .or_else(|| after.into_iter().find(|c| c.is_named()))?;

    Some((name_of(&target)?, unwrap_list(value)))
}

/// `a` in `a`, `*a`, `(a)` and in Go's `a :=` list of one; None for tuples, fields and patterns.
fn name_of(node: &N) -> Option<String> {
    let kind = node.kind();

    match kind.as_ref() {
        k if NAMES.contains(&k) => Some(node.text().to_string()),
        "expression_list" | "pointer_declarator" | "reference_declarator" => {
            only_child(node).and_then(|inner| name_of(&inner))
        }
        "variable_declaration" => named_children(node).first().and_then(name_of),
        _ => None,
    }
}

/// Go writes the value of `a := f()` as a list of one.
fn unwrap_list<'r>(node: N<'r>) -> N<'r> {
    match node.kind().as_ref() {
        "expression_list" => only_child(&node).unwrap_or(node),
        _ => node,
    }
}

/// Where the function reads or writes `name`, as byte offsets in the file, in order. A name inside
/// a string counts too, since interpolation can read it.
fn reads_of(func: &N, name: &str) -> Vec<usize> {
    let mut found = Vec::new();

    walk(func.clone(), |n| {
        let kind = n.kind();
        let in_text = kind.contains("string") || kind.contains("template");

        if NAMES.contains(&kind.as_ref()) && n.text() == name {
            found.push(n.range().start);
        } else if in_text {
            found.extend(occurrences(&n.text(), name, n.range().start));
        }
        !in_text
    });
    found.sort_unstable();
    found
}

/// The statement is the variable and nothing more: `return x`, `y = x`, or `x` as the last value.
/// Inside a call or an operator the name often reads better than the expression, so those stay.
fn hands_on(stmt: &N, name: &str) -> bool {
    let mut core = stmt.clone();
    let wrapper = |n: &N| {
        ["statement", "return", "jump", "expression_list"]
            .iter()
            .any(|word| n.kind().contains(word))
    };

    while let Some(inner) = only_child(&core).filter(|_| wrapper(&core)) {
        core = inner;
    }
    let is_name = |n: &N| NAMES.contains(&n.kind().as_ref()) && n.text() == name;

    is_name(&core)
        || assigns(&core).is_some_and(|(target, value)| {
            is_name(&unwrap_list(value)) && !target.text().contains('(')
        })
}

/// The target and the value of a plain assignment `a = b`; not `a += b`, `a == b` or a declaration.
fn assigns<'r>(node: &N<'r>) -> Option<(N<'r>, N<'r>)> {
    let plain = node.kind().contains("assignment") && node.children().any(|c| is_equals(&c));
    let target = node.field("left")?;
    let value = node.field("right")?;

    plain.then_some((target, value))
}

/// Where `name` appears as a whole word in `text`, as byte offsets in the file.
fn occurrences(text: &str, name: &str, base: usize) -> Vec<usize> {
    let word = |c: char| c.is_alphanumeric() || c == '_';

    text.match_indices(name)
        .filter(|(at, _)| {
            let before = text[..*at].chars().next_back();
            let after = text[at + name.len()..].chars().next();
            !before.is_some_and(word) && !after.is_some_and(word)
        })
        .map(|(at, _)| base + at)
        .collect()
}

/// A literal or a condition gives a value its meaning by being named; the name is the comment.
fn names_a_value(value: &N) -> bool {
    let kind = value.kind();
    let literal = [
        "true",
        "false",
        "none",
        "nil",
        "null",
        "undefined",
        "nullptr",
    ]
    .contains(&kind.as_ref())
        || [
            "literal", "string", "integer", "float", "number", "char", "boolean",
        ]
        .iter()
        .any(|word| kind.contains(word));
    let operator = value.field("operator").map(|op| op.text().to_string());
    let condition = ["comparison", "boolean_operator", "not_operator", "logical"]
        .iter()
        .any(|word| kind.contains(word))
        || operator.is_some_and(|op| {
            [
                "==", "!=", "<", ">", "<=", ">=", "&&", "||", "and", "or", "not",
            ]
            .contains(&op.as_str())
        });

    literal || condition
}

/// More than a few locals must be declared together at the top, before the first statement of logic.
fn late_declaration<'r>(
    name: &str,
    stmts: &[N<'r>],
    shape: &ShapeSpec,
    max_locals: usize,
) -> Option<(N<'r>, String)> {
    let is_local = |s: &&N| shape.locals.contains(&s.kind().as_ref());
    let locals = stmts.iter().filter(is_local).count();
    let late = stmts[stmts
        .iter()
        .position(|s| !shape.locals.contains(&s.kind().as_ref()))?..]
        .iter()
        .find(is_local)?;

    (locals > max_locals).then(|| {
        (
            late.clone(),
            format!(
                "`{name}` has {locals} locals and this one is declared after code. Declare them together at the top of the scope."
            ),
        )
    })
}
