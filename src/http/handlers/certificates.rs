use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::actions::eligibility;
use crate::models::{Course, User};

pub async fn show(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Response> {
    if !eligibility::enrollment_of(user.id, course.id).await? {
        return Ok(Redirect::to(format!("/courses/{}", course.id)).into_response());
    }

    let elig = eligibility::check(user.id, course.id).await?;
    if !elig.eligible() {
        return Ok(Redirect::to(format!("/courses/{}/grades", course.id)).into_response());
    }

    Ok(inertia::render(
        "Certificates/Show",
        props! {
            course,
            student => serde_json::json!({ "name": user.name, "email": user.email }),
            completed_lessons => elig.completed_lessons,
            quizzes_passed => elig.quizzes_passed,
            issued_at => laravel::now(),
        },
    )
    .into_response())
}
