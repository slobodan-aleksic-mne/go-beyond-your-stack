//! What finishing a path adds to the profile: a role or project goal joins Experience →
//! Projects for this year, linked to the skills the path taught (a role goal is stored as a
//! project, not a job, so it adds no work years). A stack goal is listed as learned instead.

use crate::domain::stack_plan::steps::Step;
use crate::domain::validation::NAME_MAX;
use crate::domain::{GoalKind, NewGoal, Span, UserGoalId, UserProject, UserProjectId};

/// A goal whose last open step is done; saved with the step or gap edit that finished it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalFinish {
    /// The goal.
    pub goal: UserGoalId,
    /// What it adds to the profile's projects; `None` for a stack goal.
    pub project: Option<UserProject>,
}

/// The project a finished role or project goal becomes; `None` for a stack goal.
#[must_use]
pub fn finished_project(goal: &NewGoal, steps: &[Step], year: u16) -> Option<UserProject> {
    let name = match goal.kind {
        GoalKind::Stack => return None,
        GoalKind::Role => format!("Learning path: {}", goal.title),
        GoalKind::Project => goal.title.clone(),
    };
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(UserProject {
        id: UserProjectId::new(),
        role: None,
        name: name.chars().take(NAME_MAX).collect(),
        summary: String::new(),
        span: Span {
            start: year,
            end: Some(year),
        },
        skills: (steps.iter())
            .filter(|s| s.skill.is_some())
            .map(|s| s.skill_id)
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::tests::sample;

    /// A goal of `kind` titled `title`.
    fn goal(kind: GoalKind, title: &str) -> NewGoal {
        NewGoal {
            kind,
            title: title.into(),
            stack: "rust".into(),
            role: None,
            description: None,
        }
    }

    #[test]
    fn roles_and_projects_join_experience_and_stacks_do_not() {
        let steps = sample();
        assert_eq!(
            finished_project(&goal(GoalKind::Stack, "Rust"), &steps, 2026),
            None
        );
        let role = finished_project(&goal(GoalKind::Role, "Backend  Engineer"), &steps, 2026);
        let role = role.unwrap();
        assert_eq!(role.name, "Learning path: Backend Engineer");
        assert_eq!(
            role.span,
            Span {
                start: 2026,
                end: Some(2026)
            }
        );
        assert_eq!(role.skills.len(), 4, "the capstone is no skill");
        let long = "Chat ".repeat(30);
        let project = finished_project(&goal(GoalKind::Project, &long), &steps, 2026).unwrap();
        assert_eq!(project.name.chars().count(), NAME_MAX);
    }
}
