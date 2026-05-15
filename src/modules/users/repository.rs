use std::collections::HashMap;

use chrono::Utc;
use tokio::sync::RwLock;

use super::model::User;

pub struct InMemoryUserRepository {
    users: RwLock<HashMap<String, User>>,
}

impl InMemoryUserRepository {
    #[must_use]
    pub fn seeded() -> Self {
        let now = Utc::now();
        let user = User {
            id: "demo-user".to_owned(),
            name: "Demo User".to_owned(),
            email: "demo@example.com".to_owned(),
            created_at: now,
            updated_at: now,
        };

        let mut users = HashMap::new();
        users.insert(user.id.clone(), user);

        Self {
            users: RwLock::new(users),
        }
    }

    pub async fn list(&self) -> Vec<User> {
        let users = self.users.read().await;
        let mut users = users.values().cloned().collect::<Vec<_>>();
        users.sort_by(|left, right| left.created_at.cmp(&right.created_at));
        users
    }

    pub async fn find_by_id(&self, id: &str) -> Option<User> {
        self.users.read().await.get(id).cloned()
    }

    pub async fn find_by_email(&self, email: &str) -> Option<User> {
        let normalized = email.trim().to_lowercase();

        self.users
            .read()
            .await
            .values()
            .find(|user| user.email.to_lowercase() == normalized)
            .cloned()
    }

    pub async fn insert(&self, user: User) -> User {
        self.users
            .write()
            .await
            .insert(user.id.clone(), user.clone());
        user
    }

    pub async fn update(&self, user: User) -> User {
        self.users
            .write()
            .await
            .insert(user.id.clone(), user.clone());
        user
    }

    pub async fn delete(&self, id: &str) -> bool {
        self.users.write().await.remove(id).is_some()
    }
}
