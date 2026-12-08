//! App → category rules. Evaluated locally; the user can edit them in settings.

use lockin_core::AppCategory;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    /// Case-insensitive substring matched against the app identifier.
    pub pattern: String,
    pub category: AppCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryRules {
    pub rules: Vec<Rule>,
}

impl CategoryRules {
    pub fn categorize(&self, app: &str) -> AppCategory {
        let app = app.to_lowercase();
        self.rules
            .iter()
            .find(|r| app.contains(&r.pattern))
            .map(|r| r.category)
            .unwrap_or_default()
    }
}

impl Default for CategoryRules {
    fn default() -> Self {
        use AppCategory::*;
        let table: &[(&str, AppCategory)] = &[
            ("code", Focus),
            ("cursor", Focus),
            ("xcode", Focus),
            ("intellij", Focus),
            ("terminal", Focus),
            ("iterm", Focus),
            ("notion", Focus),
            ("obsidian", Focus),
            ("anki", Focus),
            ("word", Focus),
            ("excel", Focus),
            ("figma", Focus),
            ("slack", Communication),
            ("teams", Communication),
            ("mail", Communication),
            ("outlook", Communication),
            ("zoom", Communication),
            ("discord", Distracting),
            ("youtube", Distracting),
            ("netflix", Distracting),
            ("steam", Distracting),
            ("tiktok", Distracting),
        ];
        Self {
            rules: table
                .iter()
                .map(|(p, c)| Rule {
                    pattern: (*p).to_string(),
                    category: *c,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_case_insensitively() {
        let r = CategoryRules::default();
        assert_eq!(r.categorize("com.microsoft.VSCode"), AppCategory::Focus);
        assert_eq!(r.categorize("Slack"), AppCategory::Communication);
        assert_eq!(r.categorize("unknown.app"), AppCategory::Neutral);
    }
}
