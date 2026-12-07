use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Announcement, Course, Enrollment, Lesson, LessonCompletion, Module, Quiz, QuizAttempt, User};

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let enrollments = Enrollment::query()
        .filter(Enrollment::user_id.eq(user.id))
        .order_by(Enrollment::id.desc())
        .with(Enrollment::course)
        .get()
        .await?;

    let completed_ids: Vec<u64> = LessonCompletion::query()
        .filter(LessonCompletion::user_id.eq(user.id))
        .pluck(LessonCompletion::lesson_id)
        .await?;

    let course_ids: Vec<u64> = enrollments.iter().map(|e| e.course_id).collect();

    let mut items = Vec::new();
    let mut attention = Vec::new();
    for enrollment in &enrollments {
        let course: &Course = &enrollment.course;
        let modules = Module::query()
            .filter(Module::course_id.eq(course.id))
            .with(Module::lessons.query(|lessons| lessons.order_by(Lesson::position.asc())))
            .get()
            .await?;

        let lesson_ids: Vec<u64> = modules.iter().flat_map(|m| m.lessons.iter().map(|l| l.id)).collect();
        let total = lesson_ids.len() as u64;
        let done = lesson_ids.iter().filter(|id| completed_ids.contains(id)).count() as u64;
        let progress = done.saturating_mul(100).checked_div(total).unwrap_or(0) as u8;

        // First incomplete lesson = continue target.
        let mut continue_lesson_id: Option<u64> = None;
        for id in &lesson_ids {
            if !completed_ids.contains(id) {
                continue_lesson_id = Some(*id);
                break;
            }
        }

        let quizzes = Quiz::query()
            .filter(Quiz::course_id.eq(course.id) & Quiz::is_published.eq(true))
            .get()
            .await?;
        for quiz in &quizzes {
            let passed = QuizAttempt::query()
                .filter(
                    QuizAttempt::quiz_id.eq(quiz.id) & QuizAttempt::user_id.eq(user.id) & QuizAttempt::passed.eq(true),
                )
                .exists()
                .await?;
            if !passed {
                attention.push(serde_json::json!({
                    "course_id": course.id,
                    "course_title": course.title,
                    "quiz_id": quiz.id,
                    "quiz_title": quiz.title,
                }));
            }
        }

        items.push(serde_json::json!({
            "course": course,
            "progress": progress,
            "total_lessons": total,
            "completed_lessons": done,
            "continue_lesson_id": continue_lesson_id,
            "enrolled_at": enrollment.created_at,
        }));
    }

    let announcements = Announcement::query()
        .filter(db::any(vec![
            Announcement::course_id.is_null(),
            Announcement::course_id.is_in(&course_ids),
        ]))
        .order_by(Announcement::id.desc())
        .limit(5)
        .get()
        .await?;

    let _ = User::find(user.id).await?;

    Ok(inertia::render("Dashboard", props! { items, announcements, attention }))
}
