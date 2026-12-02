use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{guests, login_links, sessions, todos};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/todos");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login-links", login_links::store)
            .middleware(Throttle::per_minute(5).bucket("login-links"));
        route.post("/guests", guests::store);
    });

    route
        .get("/login-links/{user}", login_links::show)
        .middleware(ValidateSignature);

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        resource!(todos).except([Action::Create, Action::Show, Action::Edit]);
    });

    route.fallback(async || laravel::abort(404));
}
