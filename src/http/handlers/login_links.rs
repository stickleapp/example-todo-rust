use laravel::auth::Auth;
use laravel::inertia;
use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;
use laravel::url;

use crate::http::handlers::todos;
use crate::mail::LoginLink;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct RequestLink {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn store(Valid(input): Valid<RequestLink>) -> laravel::Result<Redirect> {
    let user = User::first_or_create(User::email.eq(&input.email), create!(User { name: &input.email, .. })).await?;

    let url = url::temporary_signed_route(show, 15.minutes(), &user)?;

    mail::to(&input.email).queue(LoginLink { url }).await?;

    inertia::flash("toast", "Check your email for a login link.")?;

    Ok(Redirect::back())
}

pub async fn show(auth: Auth<User>, user: User) -> laravel::Result<Redirect> {
    auth.login(&user).remember(true).await?;

    Ok(redirect!(todos::index))
}
