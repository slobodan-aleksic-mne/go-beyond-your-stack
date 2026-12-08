//! `InMemoryUserRepository`.

use async_trait::async_trait;
use backend::domain::demo::{ANA, ANA_HOME_STACK, ANA_NAME, ANA_SKILLS};
use backend::domain::project_skill::GoalStart;
use backend::domain::{SessionToken, User, UserId, UserSettings, UserSkill, UserSkillInput};
use backend::ports::{RepoError, UserRepository};

use super::Store;
use super::session::open_in;

/// Users in memory.
#[derive(Debug, Clone)]
pub struct InMemoryUserRepository(pub Store);

#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn create(
        &self,
        user: &User,
        settings: &UserSettings,
        skills: &[UserSkillInput],
        start: Option<&GoalStart>,
        token: &SessionToken,
    ) -> Result<(), RepoError> {
        assert!(
            start.is_none(),
            "goals are stored in Postgres only: use pg_app"
        );
        let mut tables = self.0.lock();
        for input in skills {
            let skill = UserSkill {
                skill_id: input.skill_id,
                name: tables.skill_name(input.skill_id),
                level: input.level,
                years: input.years,
            };
            tables.user_skills.push((user.id, skill));
        }
        tables.users.push((user.clone(), settings.clone()));
        open_in(&mut tables, token, user.id);
        Ok(())
    }

    async fn get(&self, id: UserId) -> Result<User, RepoError> {
        let tables = self.0.lock();
        let row = tables.users.iter().find(|(user, _)| user.id == id);
        row.map(|(user, _)| user.clone())
            .ok_or(RepoError::NotFound("user"))
    }

    async fn update(&self, user: &User) -> Result<(), RepoError> {
        let mut tables = self.0.lock();
        let row = tables.users.iter_mut().find(|(u, _)| u.id == user.id);
        let (stored, _) = row.ok_or(RepoError::NotFound("user"))?;
        *stored = user.clone();
        Ok(())
    }

    async fn reset_demo(&self) -> Result<(), RepoError> {
        let mut tables = self.0.lock();
        tables.users.retain(|(user, _)| user.id != ANA);
        tables.user_skills.retain(|(user, _)| *user != ANA);
        tables.sessions.retain(|(_, user, _)| *user != ANA);
        let ana = User {
            id: ANA,
            name: ANA_NAME.into(),
            home_stack: Some(ANA_HOME_STACK.into()),
        };
        tables.users.push((ana, UserSettings::default()));
        for (name, level, years) in ANA_SKILLS {
            let skill_id = tables.skill_named(name);
            let skill = UserSkill {
                skill_id,
                name: name.into(),
                level,
                years,
            };
            tables.user_skills.push((ANA, skill));
        }
        Ok(())
    }
}
