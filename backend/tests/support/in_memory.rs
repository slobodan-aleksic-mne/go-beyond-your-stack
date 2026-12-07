//! In-memory repositories, one per port, all over one shared [`Store`] so a user written by one
//! is read by the others, as in Postgres.

pub mod job_title;
pub mod session;
pub mod skill;
pub mod user;
pub mod user_project;
pub mod user_role;
pub mod user_setting;
pub mod user_skill;

use std::sync::{Arc, Mutex, MutexGuard};

use backend::domain::graph::{GraphNode, GraphRow, SkillKinds, combine};
use backend::domain::{
    SkillId, SkillMerge, User, UserId, UserProject, UserRole, UserSettings, UserSkill,
    UserSkillInput,
};
use backend::ports::RepoError;

pub use job_title::InMemoryJobTitleRepository;
pub use session::InMemorySessionRepository;
pub use skill::InMemorySkillRepository;
pub use user::InMemoryUserRepository;
pub use user_project::InMemoryUserProjectRepository;
pub use user_role::InMemoryUserRoleRepository;
pub use user_setting::InMemoryUserSettingRepository;
pub use user_skill::InMemoryUserSkillRepository;

/// Every table the in-memory repositories share.
#[derive(Debug, Default)]
pub struct Tables {
    /// Users with their settings, oldest first.
    pub users: Vec<(User, UserSettings)>,
    /// Profile skills by user.
    pub user_skills: Vec<(UserId, UserSkill)>,
    /// Sessions: the user and whether the session is open, oldest first.
    pub sessions: Vec<(UserId, bool)>,
    /// The graph from `seed/` (combined as the seeder does), then custom skills.
    pub skills: Vec<GraphNode>,
    /// `seed/job_titles.json`.
    pub job_titles: Vec<String>,
    /// Roles by user, oldest first.
    pub roles: Vec<(UserId, UserRole)>,
    /// Projects by user, oldest first.
    pub projects: Vec<(UserId, UserProject)>,
}

/// The shared tables behind a lock.
#[derive(Debug, Clone, Default)]
pub struct Store(Arc<Mutex<Tables>>);

impl Store {
    /// A store holding the real skill graph and no users.
    pub fn seeded() -> Self {
        let skills = graph().into_iter().collect();
        let job_titles = serde_json::from_str(include_str!("../../seed/job_titles.json")).unwrap();
        Self(Arc::new(Mutex::new(Tables {
            skills,
            job_titles,
            ..Tables::default()
        })))
    }

    /// The tables, locked.
    pub fn lock(&self) -> MutexGuard<'_, Tables> {
        self.0.lock().unwrap()
    }
}

impl Tables {
    /// `NotFound("user")` for an unknown user, as the Postgres write lock reports it.
    pub fn user(&self, user: UserId) -> Result<(), RepoError> {
        let known = self.users.iter().any(|(u, _)| u.id == user);
        known.then_some(()).ok_or(RepoError::NotFound("user"))
    }

    /// Adds `rows` to the profile as Postgres does: new skills as given, held ones raised.
    pub fn merge(&mut self, user: UserId, rows: &[UserSkillInput]) -> SkillMerge {
        let mut merged = SkillMerge::default();
        for row in rows {
            let held = self
                .user_skills
                .iter_mut()
                .find(|(u, s)| *u == user && s.skill_id == row.skill_id);
            match held {
                Some((_, skill)) if row.level > skill.level || row.years > skill.years => {
                    skill.level = skill.level.max(row.level);
                    skill.years = skill.years.max(row.years);
                    merged.updated += 1;
                }
                Some(_) => {}
                None => {
                    let name = self.skill_name(row.skill_id);
                    let (level, years) = (row.level, row.years);
                    let skill = UserSkill {
                        skill_id: row.skill_id,
                        name,
                        level,
                        years,
                    };
                    self.user_skills.push((user, skill));
                    merged.added += 1;
                }
            }
        }
        merged
    }

    /// The id of a skill by name.
    pub fn skill_named(&self, name: &str) -> SkillId {
        self.skills.iter().find(|n| n.name == name).unwrap().id
    }

    /// The name of a skill.
    pub fn skill_name(&self, id: SkillId) -> String {
        self.skills
            .iter()
            .find(|n| n.id == id)
            .unwrap()
            .name
            .clone()
    }
}

/// The real graph: `skills.json` combined with `skill_kinds.json`, as the seeder stores it.
fn graph() -> Vec<GraphNode> {
    let rows: Vec<GraphRow> = serde_json::from_str(include_str!("../../seed/skills.json")).unwrap();
    let file: serde_json::Value =
        serde_json::from_str(include_str!("../../seed/skill_kinds.json")).unwrap();
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_owned();
    let names = |key: &str| file[key].as_array().unwrap().iter().map(text).collect();
    let languages = file["languages"].as_object().unwrap().values();
    let reversed = file["reversed"].as_array().unwrap().iter();
    let kinds = SkillKinds {
        languages: languages.filter(|v| v.is_string()).map(text).collect(),
        platforms: names("platforms"),
        groups: names("groups"),
        minor: names("minor"),
        reversed: reversed
            .map(|r| (text(&r["parent"]), text(&r["child"])))
            .collect(),
    };
    let graph = combine(&rows, &kinds).unwrap();
    let node = |skill: backend::domain::graph::GraphSkill| GraphNode {
        id: skill.id,
        name: skill.name,
        kind: skill.kind,
        parent: skill.parent_id,
        is_custom: false,
    };
    graph.skills.into_iter().map(node).collect()
}
