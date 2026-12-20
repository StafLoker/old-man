use crate::error::LintError;
use crate::finding::Finding;
use crate::lang::{LANGUAGES, ParsedFile, Tree, base_check};
use ast_grep_config::{CombinedScan, GlobalRules, RuleConfig, from_yaml_string};
use ast_grep_language::SupportLang;
use std::collections::HashMap;

pub const DEFAULT_MAX_PARAMS: usize = 5;

/// The rules of every language, loaded from the rules files.
pub struct StyleChecker {
    rules: Vec<RuleConfig<SupportLang>>,
}

impl StyleChecker {
    /// The rules, with the parameter limit of `too-many-params` set to `max_params`.
    pub fn new(max_params: usize) -> Result<Self, LintError> {
        match max_params {
            0..=1 => Err(LintError::BadArgument(
                "max-params must be 2 or more".into(),
            )),
            _ => Self::with_limit(max_params),
        }
    }

    fn with_limit(max_params: usize) -> Result<Self, LintError> {
        let globals = GlobalRules::default();
        let parsed: Result<Vec<_>, _> = LANGUAGES
            .iter()
            .map(|language| {
                from_yaml_string::<SupportLang>(
                    &language
                        .rules
                        .replace("{4}", &format!("{{{}}}", max_params - 1))
                        .replace("5+ parameters", &format!("{max_params}+ parameters")),
                    &globals,
                )
            })
            .collect();
        let rules = parsed.map_err(|e| LintError::Rules(e.to_string()))?;

        Ok(Self {
            rules: rules.into_iter().flatten().collect(),
        })
    }

    pub fn ids(&self) -> Vec<&str> {
        self.rules.iter().map(|r| r.id.as_str()).collect()
    }

    /// The rules of each language grouped for scanning, built once so a file does not pay for it again.
    pub fn scanners(&self) -> Scanners<'_> {
        let mut grouped: HashMap<SupportLang, Vec<&RuleConfig<SupportLang>>> = HashMap::new();

        for rule in &self.rules {
            grouped.entry(rule.language).or_default().push(rule);
        }
        Scanners {
            by_lang: grouped
                .into_iter()
                .map(|(lang, rules)| (lang, CombinedScan::new(rules)))
                .collect(),
        }
    }
}

/// The rules of each language, ready to scan a file.
pub struct Scanners<'r> {
    by_lang: HashMap<SupportLang, CombinedScan<'r, SupportLang>>,
}

impl Scanners<'_> {
    /// The findings of the style rules of the language of `file`.
    pub fn check(&self, file: &ParsedFile, root: &Tree) -> Vec<Finding> {
        self.by_lang
            .get(&file.language.lang)
            .map_or_else(Vec::new, |scan| {
                scan.scan(root, false)
                    .matches
                    .iter()
                    .flat_map(|(rule, hits)| {
                        hits.iter().map(move |hit| {
                            Finding::at(
                                &file.path,
                                hit.start_pos().line() + 1,
                                base_check(&rule.id),
                                rule.message.clone(),
                            )
                        })
                    })
                    .collect()
            })
    }
}
