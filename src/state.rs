use std::sync::Arc;

use crate::{
    config::AppConfig,
    modules::users::{repository::InMemoryUserRepository, service::UserService},
};

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub user_service: UserService,
}

impl AppState {
    #[must_use]
    pub fn new(config: AppConfig) -> Self {
        let user_repository = Arc::new(InMemoryUserRepository::seeded());
        let user_service = UserService::new(user_repository);

        Self {
            config,
            user_service,
        }
    }
}
