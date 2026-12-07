use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Course, Lesson, LessonCompletion, Module, User};

pub async fn show(Authenticated(user): Authenticated<User>, course: Course, lesson: Lesson) -> laravel::Result<Page> {
    let module = Module::query()
        .filter(Module::id.eq(lesson.module_id) & Module::course_id.eq(course.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let modules = Module::query()
        .filter(Module::course_id.eq(course.id))
        .order_by(Module::position.asc())
        .with(Module::lessons.query(|lessons| lessons.order_by(Lesson::position.asc())))
        .get()
        .await?;

    let completed_lesson_ids: Vec<u64> = LessonCompletion::query()
        .filter(LessonCompletion::user_id.eq(user.id))
        .pluck(LessonCompletion::lesson_id)
        .await?;

    // Flatten lessons in order for prev/next navigation.
    let mut ordered: Vec<&Lesson> = Vec::new();
    for m in &modules {
        for l in &m.lessons {
            ordered.push(l);
        }
    }
    let pos = ordered.iter().position(|l| l.id == lesson.id);
    let prev_id: Option<u64> = pos.and_then(|i| i.checked_sub(1)).map(|i| ordered[i].id);
    let next_id: Option<u64> = pos.map(|i| ordered.get(i + 1).map(|l| l.id)).unwrap_or(None);

    let is_completed = completed_lesson_ids.contains(&lesson.id);
    let total = ordered.len() as u64;
    let done = ordered.iter().filter(|l| completed_lesson_ids.contains(&l.id)).count() as u64;
    let progress = done.saturating_mul(100).checked_div(total).unwrap_or(0) as u8;

    let attachments = crate::models::LessonAttachment::query()
        .filter(crate::models::LessonAttachment::lesson_id.eq(lesson.id))
        .order_by(crate::models::LessonAttachment::id.asc())
        .get()
        .await?;

    let is_staff = user.role == "admin" || user.role == "guru";

    let comments = crate::models::LessonComment::query()
        .filter(crate::models::LessonComment::lesson_id.eq(lesson.id))
        .order_by(crate::models::LessonComment::id.asc())
        .with(crate::models::LessonComment::user)
        .get()
        .await?;

    Ok(inertia::render(
        "Learn/Show",
        props! {
            course,
            module,
            lesson,
            modules,
            prev_id,
            next_id,
            is_completed,
            progress,
            attachments,
            comments,
            is_staff,
        },
    ))
}

pub async fn complete(Authenticated(user): Authenticated<User>, lesson: Lesson) -> laravel::Result<Redirect> {
    let module = Module::find(lesson.module_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let exists = LessonCompletion::query()
        .filter(LessonCompletion::user_id.eq(user.id) & LessonCompletion::lesson_id.eq(lesson.id))
        .exists()
        .await?;

    if !exists {
        create_completion(user.id, lesson.id).await?;
    }

    let course = Course::find(module.course_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    Ok(redirect!(show, &course, &lesson))
}

pub async fn uncomplete(Authenticated(user): Authenticated<User>, lesson: Lesson) -> laravel::Result<Redirect> {
    if let Some(completion) = LessonCompletion::query()
        .filter(LessonCompletion::user_id.eq(user.id) & LessonCompletion::lesson_id.eq(lesson.id))
        .first()
        .await?
    {
        completion.delete().await?;
    }

    let module = Module::find(lesson.module_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let course = Course::find(module.course_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    Ok(redirect!(show, &course, &lesson))
}

async fn create_completion(user_id: u64, lesson_id: u64) -> laravel::Result<()> {
    use crate::models::{Lesson as LessonModel, User as UserModel};
    use laravel::model::create;

    let user = UserModel::find(user_id).await?.ok_or_else(|| laravel::abort(404))?;
    let lesson = LessonModel::find(lesson_id).await?.ok_or_else(|| laravel::abort(404))?;

    create!(LessonCompletion {
        user: &user,
        lesson: &lesson,
    })
    .await?;

    Ok(())
}
