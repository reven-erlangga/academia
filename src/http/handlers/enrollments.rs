use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::courses;
use crate::models::{Course, Enrollment, User};

pub async fn store(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Redirect> {
    if !course.is_published {
        return Err(laravel::abort(404));
    }

    let exists = Enrollment::query()
        .filter(Enrollment::user_id.eq(user.id) & Enrollment::course_id.eq(course.id))
        .exists()
        .await?;

    if !exists {
        create!(Enrollment {
            user: &user,
            course: &course,
        })
        .await?;
    }

    Ok(redirect!(courses::show, &course))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Redirect> {
    if let Some(enrollment) = Enrollment::query()
        .filter(Enrollment::user_id.eq(user.id) & Enrollment::course_id.eq(course.id))
        .first()
        .await?
    {
        enrollment.delete().await?;
    }

    Ok(redirect!(courses::show, &course))
}
