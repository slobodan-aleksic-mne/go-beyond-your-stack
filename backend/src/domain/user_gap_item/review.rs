//! The review list of a project goal: each suggested skill, who suggested it and where its
//! review stands.

use crate::domain::project_skill::{ProjectSkill, ReviewStatus};
use crate::domain::stack_plan::fit::Have;
use crate::domain::stack_suggestion::SuggestionSource;

/// The label on suggestions the fallback made.
const NOTICE: &str = "AI unavailable. These skills were matched to the words in your \
description; approve the ones that fit.";
/// What to do with the suggestions.
const TEXT: &str = "What this project needs next to its stack. Only approved skills join your \
gap and path.";
/// Shown when nothing was suggested.
const EMPTY: &str = "Nothing in your description points at an extra skill. Add the ones you \
need yourself.";

/// A project's suggestions as the gap shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapReview {
    /// What to do, or why the list is empty.
    pub text: &'static str,
    /// Set when the fallback made the suggestions.
    pub notice: Option<&'static str>,
    /// "2 to review · 1 approved".
    pub counts: String,
    /// The suggestions, most important first.
    pub items: Vec<ProjectSkill>,
}

/// The review of `suggestions`; a skill the user got since is left out.
#[must_use]
pub fn gap_review(suggestions: &[ProjectSkill], have: &Have) -> GapReview {
    let items: Vec<ProjectSkill> = (suggestions.iter())
        .filter(|s| !have.contains(&s.skill_id))
        .cloned()
        .collect();
    let count = |status| items.iter().filter(|s| s.status == status).count();
    let fallback = items.iter().any(|s| s.source == SuggestionSource::Fallback);
    GapReview {
        text: if items.is_empty() { EMPTY } else { TEXT },
        notice: fallback.then_some(NOTICE),
        counts: format!(
            "{} to review · {} approved",
            count(ReviewStatus::Suggested),
            count(ReviewStatus::Approved)
        ),
        items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::SkillId;

    fn suggested(name: &str, source: SuggestionSource, status: ReviewStatus) -> ProjectSkill {
        ProjectSkill {
            skill_id: SkillId::new_custom(),
            name: name.into(),
            reason: "Needed.".into(),
            source,
            status,
        }
    }

    #[test]
    fn counts_the_review_and_leaves_out_what_the_user_has() {
        let ai = SuggestionSource::Ai;
        let all = [
            suggested("Redis", ai, ReviewStatus::Suggested),
            suggested("JWT", ai, ReviewStatus::Approved),
            suggested("CSS", ai, ReviewStatus::Rejected),
            suggested("SQL", SuggestionSource::Fallback, ReviewStatus::Suggested),
        ];
        let review = gap_review(&all, &Have::from([all[3].skill_id]));
        assert_eq!((review.items.len(), review.notice), (3, None));
        assert_eq!(review.counts, "1 to review · 1 approved");
    }

    #[test]
    fn the_fallback_is_labelled_and_an_empty_list_says_what_to_do() {
        let word = suggested("SQL", SuggestionSource::Fallback, ReviewStatus::Suggested);
        let review = gap_review(&[word], &Have::new());
        assert_eq!((review.text, review.notice), (TEXT, Some(NOTICE)));
        let none = gap_review(&[], &Have::new());
        assert_eq!((none.text, none.notice), (EMPTY, None));
    }
}
