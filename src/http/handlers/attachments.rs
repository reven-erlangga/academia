use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::models::{Course, Enrollment, Lesson, LessonAttachment, Module, User};

fn is_staff(user: &User) -> bool {
    user.role == "admin" || user.role == "guru"
}

async fn course_of_lesson(lesson: &Lesson) -> laravel::Result<Course> {
    let module = Module::find_or_fail(lesson.module_id).await?;
    Course::find_or_fail(module.course_id).await
}

async fn require_access(user: &User, lesson: &Lesson) -> laravel::Result<Course> {
    let course = course_of_lesson(lesson).await?;
    if is_staff(user) {
        return Ok(course);
    }
    let enrolled = Enrollment::query()
        .filter(Enrollment::user_id.eq(user.id) & Enrollment::course_id.eq(course.id))
        .exists()
        .await?;
    if !enrolled && !lesson.is_preview {
        return Err(laravel::abort(403));
    }
    Ok(course)
}

#[laravel::input]
#[validate(authenticated)]
pub struct UploadMaterial {
    #[validate(required, max_length(120))]
    pub title: String,
    #[validate(required, max_kilobytes(15360))]
    pub file: UploadedFile,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    lesson: Lesson,
    Valid(form): Valid<UploadMaterial>,
) -> laravel::Result<Redirect> {
    if !is_staff(&user) {
        return Err(laravel::abort(403));
    }

    let original = form.file.client_name().to_string();
    let mime = form.file.content_type().map(|s| s.to_string());
    let size = form.file.size() as i64;
    let path = form.file.store("materials").await?;

    create!(LessonAttachment {
        lesson: &lesson,
        title: &form.title,
        file_path: path,
        original_name: original,
        mime_type: mime,
        size_bytes: size,
    })
    .await?;

    let course = course_of_lesson(&lesson).await?;
    Ok(redirect!(crate::http::handlers::learn::show, &course, &lesson))
}

pub async fn download(
    Authenticated(user): Authenticated<User>,
    attachment: LessonAttachment,
) -> laravel::Result<FileResponse> {
    let lesson = Lesson::find_or_fail(attachment.lesson_id).await?;
    require_access(&user, &lesson).await?;

    Ok(storage::download(&attachment.file_path)?.name(&attachment.original_name))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    attachment: LessonAttachment,
) -> laravel::Result<Redirect> {
    if !is_staff(&user) {
        return Err(laravel::abort(403));
    }
    let lesson = Lesson::find_or_fail(attachment.lesson_id).await?;
    let course = course_of_lesson(&lesson).await?;

    let _ = storage::delete(&attachment.file_path).await;
    attachment.delete().await?;

    Ok(redirect!(crate::http::handlers::learn::show, &course, &lesson))
}
