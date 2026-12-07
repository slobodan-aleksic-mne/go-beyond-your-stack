//! The labelled template draft: what stands in when AI assistance is off or the AI fails, and
//! what a custom skill the user describes in their own words starts from.

use super::{CustomDetails, DraftPrerequisite};
use crate::domain::SkillId;

/// What the template needs: the goal's title, the home stack and the plan's first skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftContext {
    /// "Elixir / Phoenix".
    pub target: String,
    /// The home stack, if any.
    pub home: Option<String>,
    /// The plan's language basics.
    pub basics: Option<(SkillId, String)>,
}

/// The template draft for `name`: after the plan's basics, four hours, three checks.
#[must_use]
pub fn template(name: &str, ctx: &DraftContext) -> CustomDetails {
    let target = &ctx.target;
    let prerequisites = (ctx.basics.iter())
        .map(|(skill_id, basics)| DraftPrerequisite {
            skill_id: *skill_id,
            name: basics.clone(),
            reason: "From the skill graph: the language basics come first.".into(),
        })
        .collect();
    CustomDetails {
        description: format!("{name}: a custom skill for your {target} goal."),
        prerequisites,
        hours: 4,
        transfer_note: format!(
            "{name}: follow the official docs, then use it in one feature of your project."
        ),
        checklist: vec![
            format!("{name} is set up in the project"),
            "One feature uses it".into(),
            "A test covers it".into(),
        ],
    }
}
