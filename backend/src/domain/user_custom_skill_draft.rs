//! A custom skill's draft (route 26): what it is, what to learn first, the hours, a transfer
//! note and a checklist. The AI proposes it, checked against the skill graph; without the AI a
//! labelled template from the graph stands in. Nothing counts toward the gap until the user
//! adds it, and then its checklist becomes the step's exercise.

use crate::domain::{SkillId, UserCustomSkillDraftId};

mod ai;
mod input;
mod template;

pub use ai::AiDraft;
pub use input::{CustomInput, ITEM_MAX};
pub use template::{DraftContext, template};

/// Shown on a draft from the template.
pub const NOTICE: &str = "AI coach unavailable. This draft comes from the skill graph and a template; review it before adding.";
/// Where every custom skill goes in the plan.
pub const PLACEMENT: &str = "Tier 2 · Core";
/// The level a custom step aims for.
pub const TARGET_LEVEL: u8 = 3;

/// Who wrote a draft.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftSource {
    /// The AI, checked against the graph.
    Ai,
    /// The template, because the AI was off or failed.
    Fallback,
    /// The user wrote or changed it.
    User,
}

impl DraftSource {
    /// Its stored and API name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ai => "ai",
            Self::Fallback => "fallback",
            Self::User => "user",
        }
    }

    /// The source named `text`, if any.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        [Self::Ai, Self::Fallback, Self::User]
            .into_iter()
            .find(|s| s.as_str() == text)
    }
}

/// A graph skill to learn first, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftPrerequisite {
    /// The graph skill.
    pub skill_id: SkillId,
    /// Its name.
    pub name: String,
    /// Why it comes first.
    pub reason: String,
}

/// What a custom step is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomDetails {
    /// What the skill is.
    pub description: String,
    /// Graph skills to learn first.
    pub prerequisites: Vec<DraftPrerequisite>,
    /// Study hours, 1–40.
    pub hours: u8,
    /// How it relates to what the user knows.
    pub transfer_note: String,
    /// 2–5 checks; they become the step's exercise.
    pub checklist: Vec<String>,
}

/// A stored draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomDraft {
    /// The draft.
    pub id: UserCustomSkillDraftId,
    /// The skill's name.
    pub name: String,
    /// Who wrote it.
    pub source: DraftSource,
    /// What the step is built from.
    pub details: CustomDetails,
}

impl CustomDraft {
    /// The fallback notice, for a draft from the template.
    #[must_use]
    pub fn notice(&self) -> Option<&'static str> {
        (self.source == DraftSource::Fallback).then_some(NOTICE)
    }

    /// "It builds on Elixir, so it comes after it in your path."
    #[must_use]
    pub fn placement_reason(&self) -> String {
        let names: Vec<&str> = (self.details.prerequisites.iter())
            .map(|p| p.name.as_str())
            .collect();
        match names.as_slice() {
            [] => "Nothing in the graph comes before it, so it follows the plan's basics.".into(),
            [one] => format!("It builds on {one}, so it comes after it in your path."),
            many => format!(
                "It builds on {}, so it comes after them in your path.",
                many.join(" and ")
            ),
        }
    }

    /// "About 5 hours · target level 3".
    #[must_use]
    pub fn effort_text(&self) -> String {
        let h = self.details.hours;
        let unit = if h == 1 { "hour" } else { "hours" };
        format!("About {h} {unit} · target level {TARGET_LEVEL}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(source: DraftSource, on: &[&str], hours: u8) -> CustomDraft {
        let ctx = DraftContext {
            target: "Elixir / Phoenix".into(),
            home: None,
            basics: None,
        };
        let mut details = template("Oban", &ctx);
        details.hours = hours;
        details.prerequisites = (on.iter())
            .map(|n| DraftPrerequisite {
                skill_id: SkillId::new_custom(),
                name: (*n).into(),
                reason: String::new(),
            })
            .collect();
        CustomDraft {
            id: UserCustomSkillDraftId::new(),
            name: "Oban".into(),
            source,
            details,
        }
    }

    #[test]
    fn sources_round_trip_and_only_the_fallback_has_a_notice() {
        for s in [DraftSource::Ai, DraftSource::Fallback, DraftSource::User] {
            assert_eq!(DraftSource::parse(s.as_str()), Some(s));
        }
        assert_eq!(DraftSource::parse("graph"), None);
        assert_eq!(draft(DraftSource::Fallback, &[], 4).notice(), Some(NOTICE));
        assert_eq!(draft(DraftSource::Ai, &[], 4).notice(), None);
    }

    #[test]
    fn placement_and_effort_read_plainly() {
        let reason = |on: &[&str]| draft(DraftSource::Ai, on, 4).placement_reason();
        assert!(reason(&[]).starts_with("Nothing in the graph"));
        assert_eq!(
            reason(&["Elixir"]),
            "It builds on Elixir, so it comes after it in your path."
        );
        assert!(
            reason(&["Elixir", "Ecto"])
                .starts_with("It builds on Elixir and Ecto, so it comes after them")
        );
        assert_eq!(
            draft(DraftSource::Ai, &[], 1).effort_text(),
            "About 1 hour · target level 3"
        );
        assert_eq!(
            draft(DraftSource::Ai, &[], 5).effort_text(),
            "About 5 hours · target level 3"
        );
    }

    #[test]
    fn the_template_builds_on_the_plans_basics() {
        let elixir = SkillId::new_custom();
        let ctx = DraftContext {
            target: "Elixir / Phoenix".into(),
            home: Some("Python / Django".into()),
            basics: Some((elixir, "Elixir".into())),
        };
        let t = template("Oban", &ctx);
        assert_eq!(
            t.description,
            "Oban: a custom skill for your Elixir / Phoenix goal."
        );
        assert_eq!(
            (t.prerequisites[0].skill_id, t.hours, t.checklist.len()),
            (elixir, 4, 3)
        );
    }
}
