use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    attachments, auth, certificates, comments, courses, dashboard, enrollments, grades, grading, learn, passwords,
    profile, quiz_attempts, quizzes, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);

        route.get("/forgot-password", passwords::show_forgot);
        route.post("/forgot-password", passwords::send_link);
        route.get("/reset-password/{token}", passwords::show_reset);
        route.post("/reset-password", passwords::reset);
    });

    route.post("/logout", auth::logout);

    route.get("/courses", courses::index);
    route.get("/courses/{course}", courses::show);

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::index);

        route.get("/profile", profile::show);
        route.put("/profile", profile::update);
        route.put("/profile/password", profile::password);

        route.post("/courses/{course}/enrollments", enrollments::store);
        route.delete("/courses/{course}/enrollments", enrollments::destroy);

        route.get("/courses/{course}/lessons/{lesson}", learn::show);
        route.post("/lessons/{lesson}/complete", learn::complete);
        route.delete("/lessons/{lesson}/complete", learn::uncomplete);

        route.get("/courses/{course}/quizzes", quizzes::index);
        route.get("/courses/{course}/quizzes/{quiz}", quizzes::show);
        route.post("/courses/{course}/quizzes/{quiz}/attempts", quiz_attempts::store);
        route.get("/quiz-attempts/{quiz_attempt}", quiz_attempts::show);

        route.get("/courses/{course}/grades", grades::show);
        route.get("/courses/{course}/certificate", certificates::show);

        route.get("/courses/{course}/quizzes/{quiz}/grading", grading::index);
        route.get("/courses/{course}/quizzes/{quiz}/grading/{quiz_attempt}", grading::show);
        route.post(
            "/courses/{course}/quizzes/{quiz}/grading/{quiz_attempt}",
            grading::grade,
        );

        route.post("/lessons/{lesson}/attachments", attachments::store);
        route.get("/attachments/{lesson_attachment}/download", attachments::download);
        route.delete("/attachments/{lesson_attachment}", attachments::destroy);

        route.post("/lessons/{lesson}/comments", comments::store);
        route.delete("/comments/{lesson_comment}", comments::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<laravel::http::middleware::PreventRequestForgery>();
}
