use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPasswordForm {
    #[validate(required, email)]
    pub email: String,
}

pub async fn show_forgot() -> Page {
    inertia::render("Auth/ForgotPassword", props! {})
}

pub async fn send_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPasswordForm>,
) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "Kalau email itu terdaftar, link reset sudah kami kirim."))
}

#[laravel::query]
pub struct ResetLinkQuery {
    #[default]
    pub email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPasswordForm {
    #[validate(required)]
    pub token: String,
    #[validate(required, email)]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset(
    passwords: Passwords<User>,
    Query(link): Query<ResetLinkQuery>,
    Params(token): Params<String>,
) -> laravel::Result<Page> {
    let valid = passwords.validate(&link.email, &token).await?;

    Ok(inertia::render(
        "Auth/ResetPassword",
        props! {
            token,
            email => link.email,
            valid,
        },
    ))
}

pub async fn reset(passwords: Passwords<User>, Valid(form): Valid<ResetPasswordForm>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(Redirect::to("/login").with("status", "Password baru tersimpan. Silakan masuk."))
}
