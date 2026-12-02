use app::models::{Todo, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_add_complete_and_delete_todos(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/todos")
        .acting_as(&user)
        .form([("title", "Buy milk")])
        .await
        .assert_redirect_to("/todos");
    let todo = Todo::first_where(Todo::user_id.eq(user.id)).await?.unwrap();

    app.patch(format!("/todos/{}", todo.id))
        .acting_as(&user)
        .form([("completed", "true")])
        .await;
    assert!(Todo::find(todo.id).await?.unwrap().completed_at.is_some());

    app.patch(format!("/todos/{}", todo.id))
        .acting_as(&user)
        .form([("completed", "false")])
        .await;
    assert!(Todo::find(todo.id).await?.unwrap().completed_at.is_none());

    app.delete(format!("/todos/{}", todo.id)).acting_as(&user).await;
    app.assert_database_empty("todos").await;

    Ok(())
}

#[laravel::test]
async fn users_only_see_and_change_their_own_todos(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let intruder = User::factory().create().await?;
    let todo = create!(Todo {
        user: &owner,
        title: "Private"
    })
    .await?;

    app.get("/todos")
        .acting_as(&intruder)
        .await
        .assert_inertia()
        .has_count("todos", 0);
    app.patch(format!("/todos/{}", todo.id))
        .acting_as(&intruder)
        .form([("completed", "true")])
        .await
        .assert_not_found();
    app.delete(format!("/todos/{}", todo.id))
        .acting_as(&intruder)
        .await
        .assert_not_found();

    app.assert_model_exists(&todo).await;

    Ok(())
}
