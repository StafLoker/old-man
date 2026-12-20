use crate::finding::Finding;
use crate::lang::{LangSpec, N, ParsedFile, function_name, walk};

pub fn check(file: &ParsedFile, functions: &[N], max: usize) -> Vec<Finding> {
    functions
        .iter()
        .filter_map(|func| {
            let cc = complexity_of(func, &file.language.spec);

            (cc > max).then(|| {
                let name = function_name(func);

                Finding::new(
                    file,
                    func,
                    "complexity",
                    format!(
                        "`{name}` has cyclomatic complexity {cc} (max {max}). Split it or flatten its branches."
                    ),
                )
                .about(&name)
            })
        })
        .collect()
}

/// Cyclomatic complexity of one function: 1 plus every decision point in its own body.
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
                    .is_some_and(|first| first.kind() == "default");

            if !is_nested_function && (is_decision || is_short_circuit) {
                count += 1;
            }
            !is_nested_function
        });
    }
    count
}
