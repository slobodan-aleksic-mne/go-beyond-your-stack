//! The step just finished: its banner, and the level check that follows a skill step
//! (completion is not mastery: the level is the user's to set).

use crate::domain::SkillId;
use std::collections::HashMap;

use crate::domain::stack_plan::states::StepState;

/// The banner after a step is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoneBanner {
    /// "Ecto is done · +60 XP".
    pub title: String,
    /// The level and what comes next.
    pub text: String,
    /// "Badge earned: Into the BEAM".
    pub badge: Option<String>,
}

/// The level dialog after a skill step is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelCheck {
    /// The skill.
    pub skill_id: SkillId,
    /// Its short name.
    pub name: String,
    /// The user's level now.
    pub current: u8,
    /// The step's target.
    pub target: u8,
    /// Whether the AI level quiz is offered.
    pub quiz: bool,
    /// The quiz's offer, or why the user picks the level instead.
    pub quiz_text: String,
}

impl LevelCheck {
    /// "Was 1 · step target 3".
    #[must_use]
    pub fn note(&self) -> String {
        format!("Was {} · step target {}", self.current, self.target)
    }

    /// Levels 1–5 with their buttons: up to the current one keeps it.
    #[must_use]
    pub fn options(&self) -> Vec<(u8, String)> {
        (1..=5)
            .map(|l| {
                let action = if l <= self.current {
                    format!("Keep level {}", self.current)
                } else {
                    format!("Set {} to level {l}", self.name)
                };
                (l, action)
            })
            .collect()
    }
}

/// A level the user set for a skill this path taught.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelChange {
    /// The skill's short name.
    pub name: String,
    /// "Lv 1 → 3".
    pub change: String,
    /// "on this path".
    pub when: String,
}

/// The levels set for the path's finished skills: `levels` are the profile's, by skill. A
/// skill the path teaches is not on the profile before, so a level there was set after.
#[must_use]
pub fn level_changes<S: std::hash::BuildHasher>(
    states: &[StepState],
    done: usize,
    levels: &HashMap<SkillId, u8, S>,
) -> Vec<LevelChange> {
    (states.iter().take(done))
        .filter_map(|x| {
            let s = x.step.skill.as_ref()?;
            let level = levels.get(&x.step.skill_id)?;
            Some(LevelChange {
                name: x.step.short.clone(),
                change: format!("Lv {} → {level}", s.base),
                when: "on this path".into(),
            })
        })
        .collect()
}

/// The banner for the step before `done`; `level` is the user's level of its skill, if set.
#[must_use]
pub fn done_banner(
    states: &[StepState],
    done: usize,
    level: Option<u8>,
    badge: Option<&str>,
) -> Option<DoneBanner> {
    let last = &states.get(done.checked_sub(1)?)?.step;
    let total = states.len();
    let steps = if done == total {
        format!("That makes {done} of {total} steps: your path is complete.")
    } else {
        format!("That makes {done} of {total} steps; your next step is unlocked.")
    };
    let (name, text) = match &last.skill {
        Some(s) => {
            let lv = match level {
                Some(l) => format!("Level set to {l}."),
                None => format!("Your level stays {} until you change it.", s.base),
            };
            (last.short.clone(), format!("{lv} {steps}"))
        }
        None => (last.name.clone(), steps),
    };
    let xp = last.xp();
    Some(DoneBanner {
        title: if xp > 0 {
            format!("{name} is done · +{xp} XP")
        } else {
            format!("{name} is done")
        },
        text,
        badge: badge.map(|b| format!("Badge earned: {b}")),
    })
}

/// The level check for the skill step before `done`; `None` after the capstone.
#[must_use]
pub fn level_check(states: &[StepState], done: usize, level: Option<u8>) -> Option<LevelCheck> {
    let last = &states.get(done.checked_sub(1)?)?.step;
    let s = last.skill.as_ref()?;
    Some(LevelCheck {
        skill_id: last.skill_id,
        name: last.short.clone(),
        current: level.unwrap_or(s.base),
        target: s.target,
        // The AI quiz comes with the LLM routes; until then the user picks the level.
        quiz: false,
        quiz_text: "Pick the level that feels right.".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::states::states_of;
    use crate::domain::stack_plan::steps::tests::sample;

    fn states() -> Vec<StepState> {
        states_of(&sample(), 0, false)
    }

    #[test]
    fn the_banner_names_the_step_just_done_and_what_comes_next() {
        let s = states();
        assert_eq!(done_banner(&s, 0, None, None), None);
        let a = done_banner(&s, 1, None, None).unwrap();
        assert_eq!(a.title, "a is done · +80 XP");
        assert_eq!(
            a.text,
            "Your level stays 0 until you change it. That makes 1 of 5 steps; your next step \
             is unlocked."
        );
        let set = done_banner(&s, 1, Some(4), Some("New")).unwrap();
        assert!(set.text.starts_with("Level set to 4."));
        assert_eq!(set.badge.as_deref(), Some("Badge earned: New"));
        let cap = done_banner(&s, 4, None, None).unwrap();
        assert_eq!(cap.title, "Build it is done");
        let last = done_banner(&s, 5, None, None).unwrap();
        assert!(last.text.ends_with("your path is complete."));
    }

    #[test]
    fn only_a_skill_step_asks_for_the_level() {
        let s = states();
        assert_eq!(level_check(&s, 0, None), None);
        assert_eq!(level_check(&s, 4, None), None, "the capstone has no level");
        let check = level_check(&s, 1, Some(2)).unwrap();
        assert_eq!((check.current, check.target, check.quiz), (2, 3, false));
        assert_eq!(check.note(), "Was 2 · step target 3");
        let options = check.options();
        assert_eq!(options[1], (2, "Keep level 2".into()));
        assert_eq!(options[2], (3, "Set a to level 3".into()));
        assert_eq!(level_check(&s, 1, None).unwrap().current, 0);
    }

    #[test]
    fn level_changes_are_the_levels_set_for_finished_skills() {
        let s = states();
        let levels: HashMap<SkillId, u8> = [(s[0].step.skill_id, 4), (s[3].step.skill_id, 5)]
            .into_iter()
            .collect();
        let changes = level_changes(&s, 4, &levels);
        assert_eq!(
            changes,
            [LevelChange {
                name: "a".into(),
                change: "Lv 0 → 4".into(),
                when: "on this path".into(),
            }]
        );
    }
}
