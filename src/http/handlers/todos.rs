use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::url;

use crate::http::handlers::login_links;
use crate::models::{Todo, TodoPolicy, User};

#[laravel::input(fills = Todo)]
#[validate(authenticated)]
pub struct NewTodo {
    #[validate(required, max_length(255))]
    pub title: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TodoChanges {
    pub completed: bool,
}

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let todos = user
        .todos()
        .order_by(Todo::completed_at.asc())
        .order_by(Todo::id)
        .get()
        .await?;

    let login_link = match user.email {
        None => Some(url::signed_route(login_links::show, &user)?),
        Some(_) => None,
    };

    Ok(inertia::render("Todos", props! { todos, loginLink => login_link }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewTodo>,
) -> laravel::Result<Redirect> {
    create!(Todo { user: &user, ..input }).await?;

    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut todo: Todo,
    Valid(input): Valid<TodoChanges>,
) -> laravel::Result<Redirect> {
    user.authorize(TodoPolicy::manage, &todo).await?;

    update!(todo {
        completed_at: input.completed.then(laravel::now)
    })
    .await?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, todo: Todo) -> laravel::Result<Redirect> {
    user.authorize(TodoPolicy::manage, &todo).await?;

    todo.delete().await?;

    Ok(redirect!(index))
}
