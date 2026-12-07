//! The pieces of a graph-built plan: a step with generic notes and exercise, and the capstone.

use super::{Capstone, Exercise, PlanSkill, plan_skill_id};
use crate::domain::SkillId;
use crate::domain::graph::Category;
use crate::domain::stack_catalog::StackChain;

/// The plan id every graph-built skill shares its synthetic ids under.
pub(super) const GRAPH: &str = "graph";

/// One step of a graph-built plan.
pub(crate) fn step(id: &str, skill_id: SkillId, name: &str, category: Category) -> PlanSkill {
    PlanSkill {
        id: id.to_owned(),
        name: name.to_owned(),
        short: name.to_owned(),
        category: category.as_str().to_owned(),
        tier: 2,
        hours: 8,
        target: 3,
        base: 0,
        needs: Vec::new(),
        home: None,
        carry: None,
        new_concept: None,
        why: String::new(),
        transfer: format!("Learn {name} from its official docs, then use it in your project."),
        template: format!(
            "{name}: work through the official docs, then use it in one small feature."
        ),
        code: None,
        exercise: Exercise {
            prompt: format!("Use {name} in a small piece of your project."),
            items: vec![
                format!("{name} is set up"),
                "One feature uses it".into(),
                "A test covers it".into(),
            ],
        },
        resources: Vec::new(),
        skill: None,
        skill_id,
        home_id: None,
        known_needs: Vec::new(),
        added: false,
        after_capstone: false,
    }
}

/// "a" or "an" before `word`, by its first letter.
fn article(word: &str) -> &'static str {
    match word.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

/// The last step: a small app on the chain's last framework, or a command-line tool.
pub(super) fn capstone(chain: &StackChain, lang: &str, target: &str) -> Capstone {
    Capstone {
        id: "capstone".into(),
        name: if chain.ids.len() > 1 {
            format!("Build {} {target} app", article(target))
        } else {
            format!("Build {} {lang} command-line tool", article(lang))
        },
        why: "Put it together in one small project with tests.".into(),
        exercise: if chain.ids.len() > 1 {
            format!("Ship a small {target} app with one feature end to end and tests.")
        } else {
            format!(
                "Write {} {lang} command-line tool that reads a file and reports on it, with tests.",
                article(lang)
            )
        },
        items: vec![
            "It runs end to end".into(),
            "Bad input gets a clear error".into(),
            "The tests pass".into(),
        ],
        resources: Vec::new(),
        skill_id: plan_skill_id(GRAPH, &format!("{}-capstone", chain.label)),
    }
}

#[cfg(test)]
mod tests {
    use super::article;

    #[test]
    fn vowels_take_an() {
        assert_eq!(article("Angular"), "an");
        assert_eq!(article("elixir"), "an");
        assert_eq!(article("Ruby"), "a");
        assert_eq!(article(""), "a");
    }
}
