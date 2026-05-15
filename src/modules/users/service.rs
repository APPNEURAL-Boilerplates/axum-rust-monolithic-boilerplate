use std::sync::Arc;

use chrono::Utc;
use uuid::Uuid;

use crate::common::error::AppError;

use super::{
    dto::{CreateUserRequest, UpdateUserRequest},
    model::User,
    repository::InMemoryUserRepository,
};

#[derive(Clone)]
pub struct UserService {
    repository: Arc<InMemoryUserRepository>,
}

impl UserService {
    #[must_use]
    pub fn new(repository: Arc<InMemoryUserRepository>) -> Self {
        Self { repository }
    }

    pub async fn list_users(&self) -> Vec<User> {
        self.repository.list().await
    }

    pub async fn create_user(&self, input: CreateUserRequest) -> Result<User, AppError> {
        input.validate()?;

        let email = input.email.trim().to_lowercase();

        if self.repository.find_by_email(&email).await.is_some() {
            return Err(AppError::conflict("A user with this email already exists."));
        }

        let now = Utc::now();
        let user = User {
            id: Uuid::new_v4().to_string(),
            name: input.name.trim().to_owned(),
            email,
            created_at: now,
            updated_at: now,
        };

        Ok(self.repository.insert(user).await)
    }

    pub async fn get_user(&self, id: &str) -> Result<User, AppError> {
        self.repository
            .find_by_id(id)
            .await
            .ok_or_else(|| AppError::not_found("User not found."))
    }

    pub async fn update_user(&self, id: &str, input: UpdateUserRequest) -> Result<User, AppError> {
        input.validate()?;

        let mut user = self.get_user(id).await?;

        if let Some(name) = input.name {
            user.name = name.trim().to_owned();
        }

        if let Some(email) = input.email {
            let normalized_email = email.trim().to_lowercase();
            let email_belongs_to_another_user = self
                .repository
                .find_by_email(&normalized_email)
                .await
                .is_some_and(|existing| existing.id != user.id);

            if email_belongs_to_another_user {
                return Err(AppError::conflict("A user with this email already exists."));
            }

            user.email = normalized_email;
        }

        user.updated_at = Utc::now();
        Ok(self.repository.update(user).await)
    }

    pub async fn delete_user(&self, id: &str) -> Result<(), AppError> {
        if self.repository.delete(id).await {
            Ok(())
        } else {
            Err(AppError::not_found("User not found."))
        }
    }
}
