use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Auth {
    pub id: i32,
    #[serde(skip_serializing)]
    pub password: String,
    pub id_current_workspace: Option<i32>,
}

impl std::fmt::Debug for Auth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("User").field("id", &self.id).finish()
    }
}

#[derive(Clone)]
pub struct AuthSession {
    pub user: Option<Auth>,
}

impl AuthSession {
    pub fn new() -> Self {
        Self { user: None }
    }
}
