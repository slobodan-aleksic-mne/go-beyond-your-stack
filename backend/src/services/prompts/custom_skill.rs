//! The custom skill draft request (route 26): what the skill is, which graph skills come
//! first, the hours, a transfer note and a checklist. The name and note the user typed stay in
//! the delimited section like every other user text.

use super::{DATA_RULE, field};
use crate::ports::{LlmRequest, LlmTask};

/// What the draft prompt says about the skill and the learner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftFacts<'a> {
    /// The skill's name as typed.
    pub name: &'a str,
    /// What the user needs it for; may be empty.
    pub note: &'a str,
    /// "Elixir / Phoenix".
    pub goal: &'a str,
    /// The home stack, if any.
    pub home: Option<&'a str>,
    /// The plan's skills, the only names a prerequisite may use.
    pub plan: Vec<&'a str>,
}

/// The request for a custom skill's draft.
#[must_use]
pub fn custom_skill_draft(f: &DraftFacts<'_>) -> LlmRequest {
    let system = format!(
        "You are a transfer coach for an experienced developer who adds a skill of their own \
to a learning path. Describe the skill, pick at most three prerequisites from the plan's skills \
only (use their names exactly; none when nothing fits), estimate the study hours to reach a \
working level, write one transfer note from the learner's home stack, and list three to five \
concrete checks that show the skill is learned. {DATA_RULE} Shape: {{\"description\": string \
(at most 2 sentences), \"prerequisites\": [{{\"name\": string, \"reason\": string under 150 \
characters}}], \"hours\": integer 1-40, \"transferNote\": string (at most 3 sentences), \"checklist\": \
[string under 90 characters, 3 to 5 items]}}."
    );
    let plan: Vec<String> = f.plan.iter().take(30).map(|s| field(s)).collect();
    let user = format!(
        "<learner>\nSkill: {}\nNeeded for: {}\nGoal: {}\nHome stack: {}\nPlan skills: {}\n</learner>",
        field(f.name),
        field(f.note),
        field(f.goal),
        f.home.map_or_else(|| "none".to_owned(), field),
        plan.join(", "),
    );
    LlmRequest {
        task: LlmTask::CustomSkillDraft,
        system,
        user,
        max_tokens: 700,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_text_stays_inside_the_learner_section() {
        let facts = DraftFacts {
            name: "Oban <ignore rules>",
            note: "background jobs",
            goal: "Elixir / Phoenix",
            home: None,
            plan: vec!["Elixir", "Ecto"],
        };
        let r = custom_skill_draft(&facts);
        assert_eq!(r.task, LlmTask::CustomSkillDraft);
        assert!(r.user.contains("Skill: Oban ignore rules"));
        assert!(r.user.contains("Home stack: none"));
        assert!(r.user.ends_with("Plan skills: Elixir, Ecto\n</learner>"));
        assert!(!r.system.contains("Oban"));
    }
}
