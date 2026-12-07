//! The draft a custom skill is added with: the stored one from route 26, the user's own
//! description and checklist over it, or the template with the user's words when they wrote
//! their own. Its step is built from it.

use super::UserGapItemService;
use crate::domain::user_custom_skill_draft::{CustomDraft, CustomInput, DraftSource, template};
use crate::domain::{FieldErrors, UserCustomSkillDraftId};
use crate::services::ServiceResult;
use crate::services::journey::Journey;
use crate::services::user_custom_skill_draft::context;

/// A custom skill as the user adds it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CustomAdd {
    /// The draft it started from, if any.
    pub draft: Option<UserCustomSkillDraftId>,
    /// The description and checklist the user kept or wrote, if sent.
    pub input: Option<CustomInput>,
}

impl UserGapItemService {
    /// The draft `name` is added with; `None` with neither a draft nor the user's words. 404
    /// for an unknown draft, 422 for a draft of another skill or an invalid description or
    /// checklist. Nothing is stored here: a new or edited draft (a new id, since stored drafts
    /// never change) is stored with the gap edit, in its transaction.
    pub(super) async fn custom_draft(
        &self,
        journey: &Journey,
        name: &str,
        add: &CustomAdd,
    ) -> ServiceResult<Option<CustomDraft>> {
        let input = add.input.as_ref().map(CustomInput::checked).transpose()?;
        let mut draft = match (add.draft, &input) {
            (Some(id), _) => self.journeys.drafts.get(journey.user.id, id).await?,
            (None, None) => return Ok(None),
            (None, Some(_)) => CustomDraft {
                id: UserCustomSkillDraftId::new(),
                name: name.to_owned(),
                source: DraftSource::User,
                details: template(name, &context(journey)),
            },
        };
        if !draft.name.eq_ignore_ascii_case(name) {
            let mut errors = FieldErrors::default();
            errors.add("draftId", "This draft is for another skill.");
            return Err(errors.into());
        }
        if let Some(input) = input {
            let d = &mut draft.details;
            if input.description != d.description || input.checklist != d.checklist {
                // Written or changed by the user: their words, labelled as theirs.
                (d.description, d.checklist) = (input.description, input.checklist);
                draft.source = DraftSource::User;
                draft.id = UserCustomSkillDraftId::new();
            }
        }
        Ok(Some(draft))
    }
}
