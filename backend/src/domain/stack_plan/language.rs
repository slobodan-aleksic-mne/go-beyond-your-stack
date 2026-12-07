//! A language on its own as a goal ("Rust", not "Rust / Axum"): the stack's plan without its
//! framework skills, with tests that need only the language and a command-line capstone.

use std::collections::{BTreeMap, HashSet};

use serde::Deserialize;

use super::{Capstone, StackPlan};

/// What a kept skill changes in the language plan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct KeepOverride {
    /// Its prerequisites without the framework.
    pub needs: Option<Vec<String>>,
    /// Its name without the framework.
    pub name: Option<String>,
    /// Its short name.
    pub short: Option<String>,
}

/// One entry of `seed/language_goals.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LanguageGoal {
    /// When the stack title does not start with it ("Node.js / Express" is TypeScript).
    pub title: Option<String>,
    /// The framework skills; anything that needs one of them leaves too.
    pub drop: Vec<String>,
    /// Skills kept with changes.
    #[serde(default)]
    pub keep: BTreeMap<String, KeepOverride>,
    /// The goal picker's text.
    pub description: String,
    /// The command-line capstone.
    pub capstone: Capstone,
}

/// The language part of `plan`, as `goal` describes it.
#[must_use]
pub fn language_plan(plan: &StackPlan, goal: &LanguageGoal) -> StackPlan {
    let mut dropped: HashSet<&str> = goal.drop.iter().map(String::as_str).collect();
    let mut skills = Vec::new();
    for skill in &plan.skills {
        let keep = goal.keep.get(&skill.id);
        let needs_dropped = skill.needs.iter().any(|n| dropped.contains(n.as_str()));
        if dropped.contains(skill.id.as_str()) || (keep.is_none() && needs_dropped) {
            dropped.insert(&skill.id);
            continue;
        }
        let mut kept = skill.clone();
        if let Some(keep) = keep {
            kept.needs = keep.needs.clone().unwrap_or(kept.needs);
            kept.name = keep.name.clone().unwrap_or(kept.name);
            kept.short = keep.short.clone().unwrap_or(kept.short);
        }
        skills.push(kept);
    }
    let title = goal.title.clone().unwrap_or_else(|| {
        let first = plan.title.split(" / ").next().unwrap_or(&plan.title);
        first.to_owned()
    });
    StackPlan {
        target: title.clone(),
        title,
        skills,
        capstone: goal.capstone.clone(),
        ..plan.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::tests::{plan, skill};

    #[test]
    fn framework_skills_and_what_needs_them_leave() {
        let mut stack = plan(vec![
            skill("rust", &[]),
            skill("axum", &["rust"]),
            skill("sqlx", &["axum"]),
            skill("tests", &["sqlx"]),
        ]);
        stack.title = "Rust / Axum".into();
        let mut goal: LanguageGoal = serde_json::from_value(serde_json::json!({
            "drop": ["axum"],
            "keep": {"tests": {"needs": ["rust"], "name": "Testing in Rust", "short": "Tests"}},
            "description": "Rust on its own.",
            "capstone": {"id": "cli", "name": "A CLI", "why": "", "exercise": "", "items": [],
                         "resources": []},
        }))
        .unwrap();
        goal.capstone.skill_id = stack.capstone.skill_id;
        let lang = language_plan(&stack, &goal);
        let ids: Vec<&str> = lang.skills.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["rust", "tests"]);
        assert_eq!(
            (lang.title.as_str(), lang.target.as_str()),
            ("Rust", "Rust")
        );
        let tests = &lang.skills[1];
        assert_eq!(
            (tests.needs.clone(), tests.short.as_str()),
            (vec!["rust".into()], "Tests")
        );
        let named = LanguageGoal {
            title: Some("TypeScript".into()),
            keep: BTreeMap::from([("tests".into(), KeepOverride::default())]),
            ..goal
        };
        let lang = language_plan(&stack, &named);
        assert_eq!(lang.title, "TypeScript");
        assert_eq!(lang.skills[1].needs, ["sqlx"], "kept as it is");
    }
}
