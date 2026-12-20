use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login_from_the_home_page(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}
