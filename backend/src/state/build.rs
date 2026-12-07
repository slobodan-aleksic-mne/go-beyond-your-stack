//! The services built from more than a few ports, and the app on Postgres.

use std::sync::Arc;

use sqlx::PgPool;

use crate::clock::SystemClock;
use crate::config::Config;
use crate::domain::stack_catalog::StackCatalog;
use crate::services::journey::Journeys;
use crate::services::{
    LearnedService, ProjectSkillService, SkillContentService, SkillExplanationService,
    SkillQuizService, UserCustomSkillDraftService, UserProjectService, UserRoleService,
    UserService,
};
use crate::state::llm::llm_client;
use crate::state::{AppState, Repositories};

impl Repositories {
    /// The profile service: it suggests a first project's skills and shows what was `learned`.
    #[must_use]
    pub fn user(
        &self,
        projects: Arc<ProjectSkillService>,
        learned: Arc<LearnedService>,
    ) -> UserService {
        UserService::new(
            self.users.clone(),
            self.user_skills.clone(),
            self.skills.clone(),
            self.job_titles.clone(),
            self.catalog.clone(),
            projects,
            learned,
        )
    }

    /// The job (role) service; `learned` marks the skills a path taught.
    #[must_use]
    pub fn user_role(&self, learned: Arc<LearnedService>) -> UserRoleService {
        UserRoleService::new(
            learned,
            self.user_roles.clone(),
            self.user_projects.clone(),
            self.user_skills.clone(),
            self.skills.clone(),
            self.job_titles.clone(),
            self.clock.clone(),
        )
    }

    /// The project service; `learned` gives the stacks learned.
    #[must_use]
    pub fn user_project(&self, learned: Arc<LearnedService>) -> UserProjectService {
        UserProjectService::new(
            learned,
            self.user_roles.clone(),
            self.user_projects.clone(),
            self.user_skills.clone(),
            self.skills.clone(),
            self.clock.clone(),
        )
    }

    /// The project suggestions: the catalog, the skill graph and the model.
    #[must_use]
    pub fn project_skill(&self) -> ProjectSkillService {
        ProjectSkillService::new(self.catalog.clone(), self.skills.clone(), self.llm.clone())
    }

    /// The step notes service: the journeys, the model and its cache.
    #[must_use]
    pub fn skill_content(&self, journeys: Arc<Journeys>) -> SkillContentService {
        SkillContentService::new(journeys, self.llm.clone(), self.skill_contents.clone())
    }

    /// The custom skill draft service: the journeys (drafts included) and the model.
    #[must_use]
    pub fn user_custom_skill_draft(&self, journeys: Arc<Journeys>) -> UserCustomSkillDraftService {
        UserCustomSkillDraftService::new(journeys, self.llm.clone())
    }

    /// The "explain more" service: the journeys, the model and its cache.
    #[must_use]
    pub fn skill_explanation(&self, journeys: Arc<Journeys>) -> SkillExplanationService {
        SkillExplanationService::new(journeys, self.llm.clone(), self.skill_explanations.clone())
    }

    /// The level quiz service: the journeys, the model and the stored quizzes.
    #[must_use]
    pub fn skill_quiz(&self, journeys: Arc<Journeys>) -> SkillQuizService {
        SkillQuizService::new(journeys, self.llm.clone(), self.skill_quizzes.clone())
    }
}

impl AppState {
    /// Every service on Postgres over `pool`, with the system clock and `catalog`.
    #[must_use]
    pub fn build(config: &Config, pool: &PgPool, catalog: Arc<StackCatalog>) -> Self {
        Self::with(
            config,
            Repositories::postgres(
                pool,
                Arc::new(SystemClock),
                catalog,
                llm_client(&config.llm),
            ),
        )
    }
}
