//! A path as Path shows it: the summary, the steps per tier with their status lines, the
//! current step and the week plan at the user's hours a week.

use crate::domain::SkillId;
use crate::domain::stack_plan::states::{StepState, StepStatus};

/// One step on Path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathStep {
    /// The skill.
    pub skill_id: SkillId,
    /// Its name.
    pub name: String,
    /// Where it is.
    pub status: StepStatus,
    /// "Up next · 6 h · +60 XP · Lv 1 → 3".
    pub status_line: String,
    /// What unlocks it.
    pub lock_note: Option<String>,
    /// Added by the user.
    pub by_user: bool,
    /// XP it gives.
    pub xp: u32,
    /// The current step.
    pub can_mark_done: bool,
    /// Why it sits there; `None` when done.
    pub reason: Option<String>,
}

/// One tier of steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathTier {
    /// "tier1", "tier2", "capstone".
    pub id: String,
    /// "Tier 1 · Foundations".
    pub title: String,
    /// "2 steps · 15 h".
    pub meta: String,
    /// Its steps.
    pub steps: Vec<PathStep>,
}

/// The step as Path shows it.
#[must_use]
pub fn path_step(x: &StepState) -> PathStep {
    let step = &x.step;
    let xp = step.xp();
    let level = step
        .skill
        .as_ref()
        .map_or_else(String::new, |s| format!(" · Lv {} → {}", s.base, s.target));
    let cost = if xp > 0 {
        format!(" · {} h · +{xp} XP", step.hours)
    } else {
        String::new()
    };
    let line = match x.status {
        StepStatus::Done if xp > 0 => format!("Done · {} h · {xp} XP", step.hours),
        StepStatus::Done => "Done".to_owned(),
        StepStatus::InProgress => format!("In progress{cost}{level}"),
        StepStatus::UpNext => format!("Up next{cost}{level}"),
        StepStatus::Locked if x.is_waiting() => {
            format!(
                "{} · {} h · +{xp} XP",
                x.lock_note.as_deref().unwrap_or_default(),
                step.hours
            )
        }
        StepStatus::Locked if xp > 0 => format!("Locked · {} h · +{xp} XP", step.hours),
        StepStatus::Locked => "Locked".to_owned(),
    };
    let why = step
        .skill
        .as_ref()
        .map_or("Puts every skill together in one project.", |s| {
            s.why.as_str()
        });
    let current = matches!(x.status, StepStatus::InProgress | StepStatus::UpNext);
    PathStep {
        skill_id: step.skill_id,
        name: step.name.clone(),
        status: x.status,
        status_line: line,
        lock_note: x.lock_note.clone().filter(|_| !x.is_waiting()),
        by_user: step.skill.as_ref().is_some_and(|s| s.added),
        xp,
        can_mark_done: current,
        reason: match x.status {
            StepStatus::Done => None,
            _ if current => Some(format!("Current step: finish it first. {why}")),
            _ => Some(why.to_owned()),
        },
    }
}

/// The tiers with at least one step.
#[must_use]
pub fn path_tiers(states: &[StepState]) -> Vec<PathTier> {
    [
        (1, "tier1", "Tier 1 · Foundations"),
        (2, "tier2", "Tier 2 · Core"),
        (3, "capstone", "Capstone"),
    ]
    .into_iter()
    .filter_map(|(tier, id, title)| {
        let steps: Vec<&StepState> = states.iter().filter(|s| s.step.tier == tier).collect();
        let hours: u32 = steps.iter().map(|s| u32::from(s.step.hours)).sum();
        let noun = if steps.len() == 1 { "step" } else { "steps" };
        let meta = if tier == 3 {
            "1 step".to_owned()
        } else {
            format!("{} {noun} · {hours} h", steps.len())
        };
        (!steps.is_empty()).then(|| PathTier {
            id: id.to_owned(),
            title: title.to_owned(),
            meta,
            steps: steps.into_iter().map(path_step).collect(),
        })
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::Trail;
    use crate::domain::stack_plan::states::states_of;
    use crate::domain::stack_plan::steps::tests::sample;

    #[test]
    fn each_status_has_its_line() {
        let lines = |done, started| -> Vec<String> {
            let states = states_of(&Trail::new(sample(), done), started);
            states.iter().map(|x| path_step(x).status_line).collect()
        };
        let open = lines(0, false);
        assert!(
            open[0].starts_with("Up next · 8 h · +80 XP · Lv"),
            "{}",
            open[0]
        );
        assert!(open[1].starts_with("Locked · 8 h"));
        assert_eq!(open[4], "Locked");
        assert!(lines(0, true)[0].starts_with("In progress"));
        let all = lines(5, false);
        assert!(all[0].starts_with("Done · 8 h · 80 XP"));
        assert_eq!(all[4], "Done");
    }

    #[test]
    fn tiers_group_the_steps() {
        let states = states_of(&Trail::new(sample(), 1), false);
        let tiers = path_tiers(&states);
        let ids: Vec<&str> = tiers.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids.first(), Some(&"tier1"));
        let steps: usize = tiers.iter().map(|t| t.steps.len()).sum();
        assert_eq!(steps, states.len());
        assert!(path_step(&states[1]).can_mark_done);
        assert_eq!(path_step(&states[0]).reason, None);
    }
}
