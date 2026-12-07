//! One skill card of the gap: its state, what it unlocks, what carries over, its level and where
//! it sits in the learn-first order.

use super::view::{GapPriority, Tone};
use crate::domain::SkillId;
use crate::domain::stack_plan::Carry;
use crate::domain::stack_plan::states::{StepState, StepStatus};

/// One card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapCard {
    /// The skill (the id its remove and add use).
    pub skill_id: SkillId,
    /// Its name.
    pub name: String,
    /// XP it gives.
    pub xp: u32,
    /// Added by the user, else from the skill graph.
    pub by_user: bool,
    /// "Locked · needs Mix & Hex".
    pub state_label: String,
    /// How the state is coloured.
    pub tone: Tone,
    /// "Unlocks Ecto, Phoenix".
    pub unlocks: Option<String>,
    /// What carries over.
    pub carry: Option<Carry>,
    /// The one new idea.
    pub new_concept: Option<String>,
    /// (from level, to level, "Lv 1 → 3 · 8 h").
    pub level: (u8, u8, String),
    /// Finished steps cannot be removed.
    pub removable: bool,
    /// `None` for done cards.
    pub priority: Option<GapPriority>,
}

/// The state of `x` among `all`, before or after the path is built.
fn state(x: &StepState, all: &[StepState], built: bool) -> (String, Tone) {
    let skill = x.step.skill.as_ref();
    let short = |id: &String| {
        all.iter()
            .find(|y| &y.step.id == id)
            .map(|y| y.step.short.clone())
    };
    let names = |ids: &[String]| ids.iter().filter_map(short).collect::<Vec<_>>().join(", ");
    let open: Vec<String> = x
        .step
        .needs
        .iter()
        .filter(|n| {
            all.iter()
                .any(|y| &y.step.id == *n && y.status != StepStatus::Done)
        })
        .cloned()
        .collect();
    if !built {
        return match skill {
            Some(s) if s.added => (
                "Added by you · after the language basics".into(),
                Tone::Ready,
            ),
            Some(s) if s.base > 0 => {
                let from = s.carry.as_ref().map_or("your stack", |c| c.from.as_str());
                (format!("Partly known from {from}"), Tone::Partly)
            }
            _ if !x.step.needs.is_empty() => (
                format!("Locked · needs {}", names(&x.step.needs)),
                Tone::Locked,
            ),
            _ => ("Ready to start".into(), Tone::Ready),
        };
    }
    match x.status {
        StepStatus::Done => ("Done".into(), Tone::Done),
        StepStatus::Locked if !open.is_empty() => {
            (format!("Locked · needs {}", names(&open)), Tone::Locked)
        }
        StepStatus::Locked => {
            let note = x
                .lock_note
                .as_deref()
                .unwrap_or("After the steps before it");
            let mut chars = note.chars();
            let lowered: String = chars
                .next()
                .map(|c| c.to_lowercase().chain(chars).collect())
                .unwrap_or_default();
            (format!("Locked · {lowered}"), Tone::Locked)
        }
        StepStatus::InProgress => ("In progress".into(), Tone::Progress),
        StepStatus::UpNext => ("Up next".into(), Tone::Ready),
    }
}

/// The card of `x`; `None` for the capstone. `rank` is its place among the open steps.
#[must_use]
pub fn card(x: &StepState, all: &[StepState], built: bool, rank: Option<usize>) -> Option<GapCard> {
    let s = x.step.skill.as_ref()?;
    let unlocks: Vec<&str> = all
        .iter()
        .filter(|y| y.step.needs.contains(&s.id))
        .map(|y| y.step.short.as_str())
        .collect();
    let (state_label, tone) = state(x, all, built);
    Some(GapCard {
        skill_id: s.skill_id,
        name: s.name.clone(),
        xp: x.step.xp(),
        by_user: s.added,
        state_label,
        tone,
        unlocks: (!unlocks.is_empty()).then(|| format!("Unlocks {}", unlocks.join(", "))),
        carry: s.carry.clone(),
        new_concept: s.new_concept.clone(),
        level: (
            s.base,
            s.target,
            format!("Lv {} → {} · {} h", s.base, s.target, s.hours),
        ),
        removable: x.status != StepStatus::Done,
        priority: rank.map(|rank| GapPriority {
            rank,
            label: match rank {
                1 => "Start here",
                2 | 3 => "Next",
                _ => "Later",
            }
            .to_owned(),
            reason: s.why.clone(),
        }),
    })
}
