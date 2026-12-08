//! Pure rules and types. Imports nothing outside itself (see `tests/architecture.rs`).

pub mod demo;
pub mod experience;
pub mod graph;
pub mod ids;
pub mod learned;
pub mod onboarding_check;
pub mod paging;
pub mod path_badge;
pub mod path_progress_report;
pub mod project_skill;
pub mod schedule;
pub mod session;
pub mod skill;
pub mod skill_checklist_item;
pub mod skill_completion;
pub mod skill_content;
pub mod skill_explanation;
pub mod skill_quiz;
pub mod skill_tree;
pub mod skill_use;
pub mod span;
pub mod stack_catalog;
pub mod stack_plan;
pub mod stack_suggestion;
pub mod stack_tier;
pub mod user;
pub mod user_custom_skill_draft;
pub mod user_gap_item;
pub mod user_gap_preview;
pub mod user_goal;
pub mod user_goal_preview;
pub mod user_path;
pub mod user_project;
pub mod user_role;
pub mod user_setting;
pub mod user_skill;
pub mod validation;
pub mod words;

pub use experience::{LinkedSkill, SkillLink, SkillMerge};
pub use ids::{
    SkillId, SkillQuizId, UserCustomSkillDraftId, UserGoalId, UserId, UserPathId, UserProjectId,
    UserRoleId,
};
pub use paging::{Page, PageRequest};
pub use session::SessionToken;
pub use skill::{RelationKind, SkillKind, SkillSource};
pub use span::Span;
pub use stack_tier::StackDistance;
pub use user::{User, UserFact};
pub use user_goal::{GoalKind, NewGoal, UserGoal};
pub use user_path::{NewPath, PathChangeKind, PathDiff, PathStepRow, UserPath};
pub use user_project::UserProject;
pub use user_role::UserRole;
pub use user_setting::{SettingId, SettingValue, UserSettings};
pub use user_skill::{SkillFilter, SkillSort, UserSkill, UserSkillInput};
pub use validation::FieldErrors;
