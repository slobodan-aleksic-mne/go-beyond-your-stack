//! In-memory repositories, one per port, all over one shared [`Store`] so a user written by one
//! is read by the others, as in Postgres.

pub mod session;
pub mod skill;
pub mod user;
pub mod user_setting;
pub mod user_skill;

use std::sync::{Arc, Mutex, MutexGuard};

use backend::domain::{SkillId, User, UserId, UserSettings, UserSkill};

pub use session::InMemorySessionRepository;
pub use skill::InMemorySkillRepository;
pub use user::InMemoryUserRepository;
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
    /// The graph from `seed/skills.json`: id and name.
    pub skills: Vec<(SkillId, String)>,
}

/// The shared tables behind a lock.
#[derive(Debug, Clone, Default)]
pub struct Store(Arc<Mutex<Tables>>);

impl Store {
    /// A store holding the real skill graph and no users.
    pub fn seeded() -> Self {
        let rows: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../seed/skills.json")).unwrap();
        let skills = rows
            .iter()
            .map(|row| {
                let id = i32::try_from(row["id"].as_i64().unwrap()).unwrap();
                (
                    SkillId::from_graph_id(id),
                    row["name"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        Self(Arc::new(Mutex::new(Tables {
            skills,
            ..Tables::default()
        })))
    }

    /// The tables, locked.
    pub fn lock(&self) -> MutexGuard<'_, Tables> {
        self.0.lock().unwrap()
    }
}

impl Tables {
    /// The id of a graph skill by name.
    pub fn skill_named(&self, name: &str) -> SkillId {
        self.skills.iter().find(|(_, n)| n == name).unwrap().0
    }

    /// The name of a skill.
    pub fn skill_name(&self, id: SkillId) -> String {
        self.skills
            .iter()
            .find(|(s, _)| *s == id)
            .unwrap()
            .1
            .clone()
    }
}
