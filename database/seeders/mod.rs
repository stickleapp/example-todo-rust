use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Todo, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    for title in ["Milk", "Eggs", "Coffee"] {
        create!(Todo { user: &user, title }).await?;
    }

    Ok(())
}
