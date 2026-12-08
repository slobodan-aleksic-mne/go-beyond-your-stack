//! What the user's learning paths gave them, for Profile: finished skills, learned stacks, earned
//! badges and what they aim for now. Derived from progress, never stored.

use chrono::{DateTime, Utc};

use crate::domain::{GoalKind, UserGoal, UserPathId, UserSkill};

mod icon;
mod taught;

pub use icon::stack_icon;
pub use taught::{Taught, taught};

/// A stack goal whose path is finished.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LearnedStack {
    /// The stack's key.
    pub key: String,
    /// "Elixir / Phoenix".
    pub name: String,
    /// When its last step was done.
    pub finished_at: DateTime<Utc>,
    /// The skills its path taught, in path order.
    pub skills: Vec<UserSkill>,
}

/// The badges earned on one path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarnedBadges {
    /// The path's latest version.
    pub path: UserPathId,
    /// The goal's title.
    pub title: String,
    /// The stack the path is on ("Elixir / Phoenix").
    pub stack: String,
    /// "Bridge builder", …
    pub badges: Vec<String>,
}

/// What the user aims for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Aim {
    /// An open goal, as a sentence: "Moving from Django to Phoenix."
    Open(String),
    /// The latest goal is finished: its title.
    Finished(String),
}

/// Everything the paths gave the user.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Learned {
    /// Finished skills with a level (completion is not mastery: one the user never rated and
    /// nothing carried over to is left out), each once. Their years are 0.
    pub skills: Vec<UserSkill>,
    /// Finished stack goals, the latest chosen first.
    pub stacks: Vec<LearnedStack>,
    /// Paths with earned badges, the current goal first.
    pub badges: Vec<EarnedBadges>,
    /// Badges still to earn on the open path.
    pub to_earn: usize,
    /// The current goal has a path that is not finished.
    pub is_learning: bool,
    /// The current goal; `None` before the first.
    pub aim: Option<Aim>,
}

impl Learned {
    /// Adds a finished skill; one that is there keeps the higher level.
    pub fn add(&mut self, skill: UserSkill) {
        match (self.skills.iter_mut()).find(|s| s.skill_id == skill.skill_id) {
            Some(known) => known.level = known.level.max(skill.level),
            None => self.skills.push(skill),
        }
    }

    /// Adds a path's badges, if it has any; a goal chosen again keeps the entry with more.
    pub fn earn(&mut self, badges: EarnedBadges) {
        match (self.badges.iter_mut()).find(|b| b.title == badges.title) {
            Some(known) if known.badges.len() >= badges.badges.len() => {}
            Some(known) => *known = badges,
            None if badges.badges.is_empty() => {}
            None => self.badges.push(badges),
        }
    }
}

/// What `goal` on `stack` ("Elixir / Phoenix") means for a user from `home`.
#[must_use]
pub fn aim(goal: &UserGoal, stack: &str, home: Option<&str>) -> Aim {
    let chosen = &goal.goal;
    if goal.finished_at.is_some() {
        return Aim::Finished(chosen.title.clone());
    }
    let last = |label: &str| label.rsplit(" / ").next().unwrap_or_default().to_owned();
    Aim::Open(match chosen.kind {
        GoalKind::Project => "Working toward your project.".into(),
        GoalKind::Role => format!("Aiming for {}.", chosen.title),
        GoalKind::Stack => match home {
            Some(home) => format!("Moving from {} to {}.", last(home), last(stack)),
            None => format!("Learning {}.", last(stack)),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{NewGoal, SkillId, UserGoalId, UserId};

    fn goal(kind: GoalKind, title: &str) -> UserGoal {
        UserGoal {
            id: UserGoalId::new(),
            user: UserId::new(),
            goal: NewGoal {
                kind,
                title: title.into(),
                stack: "elixir".into(),
                role: None,
                description: None,
            },
            is_active: true,
            finished_at: None,
        }
    }

    #[test]
    fn the_aim_names_the_goal() {
        let of = |g: &UserGoal, home| aim(g, "Elixir / Phoenix", home);
        let mut stack = goal(GoalKind::Stack, "Elixir / Phoenix");
        let moving = Aim::Open("Moving from Django to Phoenix.".into());
        assert_eq!(of(&stack, Some("Python / Django")), moving);
        assert_eq!(of(&stack, None), Aim::Open("Learning Phoenix.".into()));
        let role = goal(GoalKind::Role, "Tech Lead · Go");
        assert_eq!(
            of(&role, None),
            Aim::Open("Aiming for Tech Lead · Go.".into())
        );
        let project = goal(GoalKind::Project, "A shop");
        let working = Aim::Open("Working toward your project.".into());
        assert_eq!(of(&project, None), working);
        stack.finished_at = Some(Utc::now());
        assert_eq!(of(&stack, None), Aim::Finished("Elixir / Phoenix".into()));
    }

    #[test]
    fn a_goal_chosen_again_shows_its_badges_once() {
        let mut learned = Learned::default();
        let earned = |badges: &[&str]| EarnedBadges {
            path: UserPathId::new(),
            title: "Rust".into(),
            stack: "Rust".into(),
            badges: badges.iter().map(|b| (*b).to_owned()).collect(),
        };
        for badges in [&[][..], &["Boss"], &[], &["Bridge", "Boss"]] {
            learned.earn(earned(badges));
        }
        assert_eq!(learned.badges.len(), 1);
        assert_eq!(learned.badges[0].badges, ["Bridge", "Boss"]);
    }

    #[test]
    fn a_skill_learned_twice_keeps_the_higher_level() {
        let mut learned = Learned::default();
        let skill = |level| UserSkill {
            skill_id: SkillId(uuid::Uuid::nil()),
            name: "Ecto".into(),
            level,
            years: 0,
        };
        for level in [2, 3, 1] {
            learned.add(skill(level));
        }
        assert_eq!(learned.skills, [skill(3)]);
    }
}
