//! `complexity`: the cyclomatic complexity of each function.

use crate::finding::Finding;
use crate::lang::{LangSpec, N, ParsedFile, function_name, walk};

pub const COMPLEXITY: &str = "complexity";

pub const CHECKS: [&str; 1] = [COMPLEXITY];

pub const DEFAULT_MAX_COMPLEXITY: usize = 10;

pub fn check(file: &ParsedFile, functions: &[N], max: usize) -> Vec<Finding> {
    functions
        .iter()
        .filter_map(|func| {
            let cc = complexity_of(func, &file.language.spec);

            (cc > max).then(|| {
                let name = function_name(func, file.language.spec.name_kinds);

                Finding::new(
                    file,
                    func,
                    COMPLEXITY,
                    format!(
                        "`{name}` has cyclomatic complexity {cc} (max {max}). Split it or flatten its branches."
                    ),
                )
                .about(&name)
            })
        })
        .collect()
}

fn complexity_of(func: &N, spec: &LangSpec) -> usize {
    let mut count = 1;

    for child in func.children() {
        walk(child, |n| {
            let kind = n.kind();
            let is_short_circuit = kind == spec.binary_kind
                && n.field("operator")
                    .is_some_and(|op| spec.short_circuit.contains(&op.text().as_ref()));
            let is_nested_function = spec.functions.contains(&kind.as_ref());

            let is_decision = spec.decisions.contains(&kind.as_ref())
                && !n
                    .children()
                    .next()
                    .is_some_and(|first| first.kind() == spec.default_marker);

            if !is_nested_function && (is_decision || is_short_circuit) {
                count += 1;
            }
            !is_nested_function
        });
    }
    count
}
