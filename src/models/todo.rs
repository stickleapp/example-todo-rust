use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Todo {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct TodoPolicy;

#[policy]
impl TodoPolicy {
    pub fn manage(user: &User, todo: &Todo) -> Access {
        if user.id == todo.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
