use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Course, Enrollment, Quiz, QuizAttempt, User};

async fn require_enrollment(user: &User, course: &Course) -> laravel::Result<bool> {
    Enrollment::query()
        .filter(Enrollment::user_id.eq(user.id) & Enrollment::course_id.eq(course.id))
        .exists()
        .await
}

pub async fn index(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Response> {
    if !require_enrollment(&user, &course).await? {
        return Ok(Redirect::to(format!("/courses/{}", course.id)).into_response());
    }

    let quizzes = Quiz::query()
        .filter(Quiz::course_id.eq(course.id) & Quiz::is_published.eq(true))
        .order_by(Quiz::position.asc())
        .get()
        .await?;

    let mut quiz_meta: Vec<serde_json::Value> = Vec::new();
    for quiz in &quizzes {
        let question_count = crate::models::QuizQuestion::query()
            .filter(crate::models::QuizQuestion::quiz_id.eq(quiz.id))
            .count()
            .await?;
        let attempt_count = QuizAttempt::query()
            .filter(QuizAttempt::quiz_id.eq(quiz.id) & QuizAttempt::user_id.eq(user.id))
            .count()
            .await?;
        quiz_meta.push(serde_json::json!({
            "id": quiz.id,
            "question_count": question_count,
            "attempt_count": attempt_count,
        }));
    }

    Ok(inertia::render("Quizzes/Index", props! { course, quizzes, quiz_meta }).into_response())
}

pub async fn show(Authenticated(user): Authenticated<User>, course: Course, quiz: Quiz) -> laravel::Result<Page> {
    if quiz.course_id != course.id || !quiz.is_published {
        return Err(laravel::abort(404));
    }
    if !require_enrollment(&user, &course).await? {
        return Err(laravel::abort(403));
    }

    let questions = crate::models::QuizQuestion::query()
        .filter(crate::models::QuizQuestion::quiz_id.eq(quiz.id))
        .order_by(crate::models::QuizQuestion::position.asc())
        .get()
        .await?;

    // Jangan bocorkan kunci jawaban ke browser.
    let public_questions: Vec<serde_json::Value> = questions
        .iter()
        .map(|q| {
            serde_json::json!({
                "id": q.id,
                "question": q.question,
                "question_type": q.question_type,
                "options": q.options,
                "points": q.points,
                "position": q.position,
            })
        })
        .collect();

    let attempts = QuizAttempt::query()
        .filter(QuizAttempt::quiz_id.eq(quiz.id) & QuizAttempt::user_id.eq(user.id))
        .order_by(QuizAttempt::id.desc())
        .limit(5)
        .get()
        .await?;

    let best_score: Option<i32> = attempts.iter().map(|a| a.score).max();
    let is_staff = user.role == "admin" || user.role == "guru";

    Ok(inertia::render(
        "Quizzes/Show",
        props! {
            course,
            quiz,
            questions => public_questions,
            attempts,
            best_score,
            is_staff,
        },
    ))
}
