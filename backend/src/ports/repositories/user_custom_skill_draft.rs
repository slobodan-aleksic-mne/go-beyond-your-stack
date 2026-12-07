//! A user's custom skill drafts (`user_custom_skill_drafts`): kept until the skill is added,
//! then the gap item that adds it points at the draft its step is built from. A draft never
//! changes once stored; one the user edited is stored with the gap add, in its transaction.

use async_trait::async_trait;

use crate::domain::user_custom_skill_draft::CustomDraft;
use crate::domain::{UserCustomSkillDraftId, UserId};
use crate::ports::RepoError;

/// Reads and writes drafts.
#[async_trait]
pub trait UserCustomSkillDraftRepository: Send + Sync + std::fmt::Debug {
    /// `user`'s draft `id`; `NotFound("draft")` for an unknown id or another user's.
    async fn get(&self, user: UserId, id: UserCustomSkillDraftId)
    -> Result<CustomDraft, RepoError>;

    /// Stores the new `draft` for `user`. Drafts never change (the user's edits are a new
    /// draft); `Conflict` when its id is already stored.
    async fn save(&self, user: UserId, draft: &CustomDraft) -> Result<(), RepoError>;
}
