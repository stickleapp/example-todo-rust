use laravel::auth::Auth;
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::todos;
use crate::models::User;

pub async fn store(auth: Auth<User>) -> laravel::Result<Redirect> {
    let user = create!(User { name: "Guest" }).await?;

    auth.login(&user).remember(true).await?;

    Ok(redirect!(todos::index))
}
