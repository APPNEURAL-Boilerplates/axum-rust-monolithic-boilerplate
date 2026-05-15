use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::common::error::AppError;

use super::model::User;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
}

impl CreateUserRequest {
    pub fn validate(&self) -> Result<(), AppError> {
        validate_name(&self.name)?;
        validate_email(&self.email)?;
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserRequest {
    pub name: Option<String>,
    pub email: Option<String>,
}

impl UpdateUserRequest {
    pub fn validate(&self) -> Result<(), AppError> {
        if let Some(name) = &self.name {
            validate_name(name)?;
        }

        if let Some(email) = &self.email {
            validate_email(email)?;
        }

        if self.name.is_none() && self.email.is_none() {
            return Err(AppError::validation("At least one field must be provided."));
        }

        Ok(())
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserResponse {
    pub id: String,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

fn validate_name(name: &str) -> Result<(), AppError> {
    let trimmed = name.trim();

    if trimmed.is_empty() {
        return Err(AppError::validation("Name is required.").with_details(json!({
            "field": "name",
            "rule": "required"
        })));
    }

    if trimmed.len() > 120 {
        return Err(AppError::validation("Name must be 120 characters or fewer.").with_details(json!({
            "field": "name",
            "rule": "maxLength",
            "max": 120
        })));
    }

    Ok(())
}

fn validate_email(email: &str) -> Result<(), AppError> {
    let trimmed = email.trim();
    let has_single_at = trimmed.matches('@').count() == 1;
    let has_dot_after_at = trimmed
        .split_once('@')
        .is_some_and(|(_, domain)| domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.'));

    if trimmed.is_empty() || !has_single_at || !has_dot_after_at {
        return Err(AppError::validation("Email must be a valid email address.").with_details(json!({
            "field": "email",
            "rule": "email"
        })));
    }

    Ok(())
}
