use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::eligibility;
use crate::models::{Course, Quiz, QuizAttempt, User};

pub async fn show(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Page> {
    let is_staff = user.role == "admin" || user.role == "guru";
    if !is_staff && !eligibility::enrollment_of(user.id, course.id).await? {
        return Err(laravel::abort(403));
    }

    let target_user_id = user.id;
    let elig = eligibility::check(target_user_id, course.id).await?;

    let quizzes = Quiz::query()
        .filter(Quiz::course_id.eq(course.id) & Quiz::is_published.eq(true))
        .order_by(Quiz::position.asc())
        .get()
        .await?;

    let mut quiz_rows = Vec::new();
    for quiz in &quizzes {
        let attempts = QuizAttempt::query()
            .filter(QuizAttempt::quiz_id.eq(quiz.id) & QuizAttempt::user_id.eq(target_user_id))
            .order_by(QuizAttempt::id.desc())
            .get()
            .await?;
        let best: Option<i32> = attempts.iter().map(|a| a.score).max();
        let passed = attempts.iter().any(|a| a.passed);
        let latest = attempts.first().map(|a| {
            serde_json::json!({
                "id": a.id,
                "score": a.score,
                "max_score": a.max_score,
                "passed": a.passed,
                "completed_at": a.completed_at,
            })
        });
        quiz_rows.push(serde_json::json!({
            "quiz": quiz,
            "attempt_count": attempts.len(),
            "best_score": best,
            "passed": passed,
            "latest": latest,
        }));
    }

    Ok(inertia::render(
        "Grades/Show",
        props! {
            course,
            progress => serde_json::json!({
                "completed": elig.completed_lessons,
                "total": elig.total_lessons,
            }),
            quizzes => quiz_rows,
            eligible => elig.eligible(),
        },
    ))
}
