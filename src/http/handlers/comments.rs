use laravel::model::create;
use laravel::prelude::*;

use crate::actions::eligibility;
use crate::models::{Course, Lesson, LessonComment, Module, User};

async fn can_comment(user: &User, lesson: &Lesson) -> laravel::Result<bool> {
    if user.role == "admin" || user.role == "guru" {
        return Ok(true);
    }
    let module = Module::find_or_fail(lesson.module_id).await?;
    if lesson.is_preview {
        return Ok(true);
    }
    eligibility::enrollment_of(user.id, module.course_id).await
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewComment {
    #[validate(required, max_length(2000))]
    pub body: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    lesson: Lesson,
    Valid(form): Valid<NewComment>,
) -> laravel::Result<Redirect> {
    if !can_comment(&user, &lesson).await? {
        return Err(laravel::abort(403));
    }

    create!(LessonComment {
        lesson: &lesson,
        user: &user,
        body: form.body,
    })
    .await?;

    let module = Module::find_or_fail(lesson.module_id).await?;
    let course = Course::find_or_fail(module.course_id).await?;
    Ok(redirect!(crate::http::handlers::learn::show, &course, &lesson))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, comment: LessonComment) -> laravel::Result<Redirect> {
    if comment.user_id != user.id && user.role != "admin" && user.role != "guru" {
        return Err(laravel::abort(403));
    }

    let lesson = Lesson::find_or_fail(comment.lesson_id).await?;
    let module = Module::find_or_fail(lesson.module_id).await?;
    let course = Course::find_or_fail(module.course_id).await?;

    comment.delete().await?;

    Ok(redirect!(crate::http::handlers::learn::show, &course, &lesson))
}
