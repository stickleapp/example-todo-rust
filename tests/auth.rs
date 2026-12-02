use app::http::handlers::login_links;
use app::mail::LoginLink;
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;
use laravel::url;

#[laravel::test]
async fn a_magic_link_signs_up_and_logs_in(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/login-links")
        .form([("email", "Taylor@Example.com")])
        .await
        .assert_redirect()
        .assert_guest();

    mail.assert_queued_where::<LoginLink>(|queued| queued.has_to("taylor@example.com"));
    let link = mail.queued::<LoginLink>()[0].mailable().url.clone();
    let user = User::first_where(User::email.eq("taylor@example.com")).await?.unwrap();

    app.get(&link)
        .await
        .assert_redirect_to("/todos")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_magic_link_expires_after_fifteen_minutes(app: Application) {
    let mail = mail::fake();

    app.post("/login-links").form([("email", "taylor@example.com")]).await;
    let link = mail.queued::<LoginLink>()[0].mailable().url.clone();

    app.travel(16.minutes());

    app.get(&link).await.assert_forbidden().assert_guest();
}

#[laravel::test]
async fn a_guest_can_return_with_their_personal_link(app: Application) -> laravel::Result<()> {
    let response = app.post("/guests").await;
    response.assert_redirect_to("/todos").assert_authenticated();

    let guest = User::first_where(User::email.is_null()).await?.unwrap();
    let link = url::signed_route(login_links::show, &guest)?;

    app.get("/todos")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("loginLink", link.as_str());

    app.travel(30.days());

    app.get(&link)
        .await
        .assert_redirect_to("/todos")
        .assert_authenticated_as(&guest);

    Ok(())
}
