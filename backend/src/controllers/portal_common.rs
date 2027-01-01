//! Shared helpers for the member portal controllers.
//!
//! The portal endpoints are only available to associated cooperative members,
//! so resolving the authenticated user to its member record is a rule several
//! controllers share. It lives here instead of in any one of them so no
//! controller owns a rule another depends on.

use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::member::Member;
use crate::repositories::container::AppContainer;

/// Resolves the authenticated user to its member record, refusing users that
/// are not yet associated with a cooperative unit.
pub(crate) async fn require_member(container: &AppContainer, user_id: Uuid) -> AppResult<Member> {
    container
        .members
        .find_by_user_id(&user_id)
        .await
        .map_err(AppError::Database)?
        .ok_or_else(|| AppError::Forbidden("a cooperative member record is required".to_string()))
}
