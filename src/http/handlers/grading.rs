use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Course, Quiz, QuizAnswer, QuizAttempt, QuizQuestion, User};

fn staff(user: &User) -> laravel::Result<()> {
    if user.role == "admin" || user.role == "guru" {
        Ok(())
    } else {
        Err(laravel::abort(403))
    }
}

pub async fn index(Authenticated(user): Authenticated<User>, course: Course, quiz: Quiz) -> laravel::Result<Page> {
    staff(&user)?;
    if quiz.course_id != course.id {
        return Err(laravel::abort(404));
    }

    let attempts = QuizAttempt::query()
        .filter(QuizAttempt::quiz_id.eq(quiz.id))
        .order_by(QuizAttempt::id.desc())
        .with(QuizAttempt::user)
        .get()
        .await?;

    let mut rows = Vec::new();
    for attempt in &attempts {
        let pending = QuizAnswer::query()
            .filter(QuizAnswer::attempt_id.eq(attempt.id) & QuizAnswer::graded_at.is_null())
            .with(QuizAnswer::question)
            .get()
            .await?;
        let pending_essays = pending.iter().filter(|a| a.question.question_type == "essay").count();
        rows.push(serde_json::json!({
            "attempt": attempt,
            "student": &*attempt.user,
            "pending_essays": pending_essays,
        }));
    }

    Ok(inertia::render("Grading/Index", props! { course, quiz, rows }))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    course: Course,
    quiz: Quiz,
    attempt: QuizAttempt,
) -> laravel::Result<Page> {
    staff(&user)?;
    if quiz.course_id != course.id || attempt.quiz_id != quiz.id {
        return Err(laravel::abort(404));
    }

    let questions = QuizQuestion::query()
        .filter(QuizQuestion::quiz_id.eq(quiz.id))
        .order_by(QuizQuestion::position.asc())
        .get()
        .await?;

    let answers = QuizAnswer::query()
        .filter(QuizAnswer::attempt_id.eq(attempt.id))
        .get()
        .await?;

    let detail: Vec<serde_json::Value> = questions
        .iter()
        .map(|q| {
            let ans = answers.iter().find(|a| a.question_id == q.id);
            serde_json::json!({
                "question_id": q.id,
                "question": q.question,
                "question_type": q.question_type,
                "options": q.options,
                "points": q.points,
                "correct_answer": q.correct_answer,
                "given": ans.and_then(|a| a.answer.clone()),
                "points_earned": ans.map(|a| a.points_earned).unwrap_or(0),
                "feedback": ans.and_then(|a| a.feedback.clone()),
                "graded_at": ans.and_then(|a| a.graded_at),
            })
        })
        .collect();

    let student = crate::models::User::find_or_fail(attempt.user_id).await?;

    Ok(inertia::render(
        "Grading/Show",
        props! { course, quiz, attempt, student, detail },
    ))
}

#[laravel::input]
pub struct GradeItem {
    pub question_id: u64,
    pub points: i32,
    pub feedback: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct GradeForm {
    pub grades: Vec<GradeItem>,
}

pub async fn grade(
    Authenticated(user): Authenticated<User>,
    course: Course,
    quiz: Quiz,
    attempt: QuizAttempt,
    Valid(form): Valid<GradeForm>,
) -> laravel::Result<Redirect> {
    staff(&user)?;
    if quiz.course_id != course.id || attempt.quiz_id != quiz.id {
        return Err(laravel::abort(404));
    }

    let questions = QuizQuestion::query()
        .filter(QuizQuestion::quiz_id.eq(quiz.id))
        .get()
        .await?;

    for item in &form.grades {
        let Some(question) = questions.iter().find(|q| q.id == item.question_id) else {
            continue;
        };
        // Hanya essay yang dinilai manual; PG dinilai otomatis.
        if question.question_type != "essay" {
            continue;
        }
        let Some(mut answer) = QuizAnswer::query()
            .filter(QuizAnswer::attempt_id.eq(attempt.id) & QuizAnswer::question_id.eq(item.question_id))
            .first()
            .await?
        else {
            continue;
        };

        let points = item.points.clamp(0, question.points);
        update!(answer {
            points_earned: points,
            is_correct: points > 0,
            feedback: item.feedback.clone(),
            graded_at: Some(laravel::now()),
        })
        .await?;
    }

    // Hitung ulang skor dari semua jawaban.
    let answers = QuizAnswer::query()
        .filter(QuizAnswer::attempt_id.eq(attempt.id))
        .get()
        .await?;
    let score: i32 = answers.iter().map(|a| a.points_earned).sum();
    let percent = if attempt.max_score > 0 {
        score * 100 / attempt.max_score
    } else {
        0
    };

    let mut attempt = QuizAttempt::find_or_fail(attempt.id).await?;
    update!(attempt {
        score,
        passed: percent >= quiz.pass_score,
    })
    .await?;

    Ok(redirect!(show, &course, &quiz, &attempt))
}
