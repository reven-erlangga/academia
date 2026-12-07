use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Course, Enrollment, Quiz, QuizAnswer, QuizAttempt, QuizQuestion, User};

#[laravel::input]
pub struct AttemptAnswerInput {
    pub question_id: u64,
    pub answer: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SubmitAttempt {
    #[validate(min_items(1))]
    pub answers: Vec<AttemptAnswerInput>,
}

fn grade(question: &QuizQuestion, given: Option<&str>) -> (bool, i32) {
    let given = given.unwrap_or("").trim();
    match question.question_type.as_str() {
        "multiple_choice" | "true_false" => {
            let expected = question.correct_answer.as_deref().unwrap_or("").trim();
            if !given.is_empty() && given.eq_ignore_ascii_case(expected) {
                (true, question.points)
            } else {
                (false, 0)
            }
        }
        // Essay / jawaban singkat dinilai manual oleh guru (0 dulu).
        _ => (false, 0),
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    course: Course,
    quiz: Quiz,
    Valid(form): Valid<SubmitAttempt>,
) -> laravel::Result<Redirect> {
    if quiz.course_id != course.id || !quiz.is_published {
        return Err(laravel::abort(404));
    }
    let enrolled = Enrollment::query()
        .filter(Enrollment::user_id.eq(user.id) & Enrollment::course_id.eq(course.id))
        .exists()
        .await?;
    if !enrolled {
        return Err(laravel::abort(403));
    }

    let questions = QuizQuestion::query()
        .filter(QuizQuestion::quiz_id.eq(quiz.id))
        .get()
        .await?;

    let max_score: i32 = questions.iter().map(|q| q.points).sum();

    let attempt = create!(QuizAttempt {
        quiz: &quiz,
        user: &user,
        max_score,
    })
    .await?;

    let mut score: i32 = 0;
    for question in &questions {
        let given: Option<String> = form
            .answers
            .iter()
            .find(|a| a.question_id == question.id)
            .and_then(|a| a.answer.clone());
        let (is_correct, points) = grade(question, given.as_deref());

        create!(QuizAnswer {
            attempt: &attempt,
            question: question,
            answer: given,
            is_correct,
            points_earned: points,
        })
        .await?;

        score += points;
    }

    let percent = if max_score > 0 { score * 100 / max_score } else { 0 };
    let passed = percent >= quiz.pass_score;

    {
        let mut attempt = QuizAttempt::find_or_fail(attempt.id).await?;
        update!(attempt {
            score,
            passed,
            completed_at: Some(laravel::now()),
        })
        .await?;
    }

    Ok(redirect!(show, &attempt))
}

pub async fn show(Authenticated(user): Authenticated<User>, attempt: QuizAttempt) -> laravel::Result<Page> {
    if attempt.user_id != user.id {
        return Err(laravel::abort(403));
    }

    let quiz = Quiz::find_or_fail(attempt.quiz_id).await?;
    let course = Course::find_or_fail(quiz.course_id).await?;

    let questions = QuizQuestion::query()
        .filter(QuizQuestion::quiz_id.eq(quiz.id))
        .order_by(QuizQuestion::position.asc())
        .get()
        .await?;

    let answers = QuizAnswer::query()
        .filter(QuizAnswer::attempt_id.eq(attempt.id))
        .with(QuizAnswer::question)
        .get()
        .await?;

    let detail: Vec<serde_json::Value> = questions
        .iter()
        .map(|q| {
            let ans = answers.iter().find(|a| a.question_id == q.id);
            serde_json::json!({
                "id": q.id,
                "question": q.question,
                "question_type": q.question_type,
                "options": q.options,
                "points": q.points,
                "correct_answer": q.correct_answer,
                "given": ans.and_then(|a| a.answer.clone()),
                "is_correct": ans.map(|a| a.is_correct).unwrap_or(false),
                "points_earned": ans.map(|a| a.points_earned).unwrap_or(0),
                "feedback": ans.and_then(|a| a.feedback.clone()),
            })
        })
        .collect();

    Ok(inertia::render(
        "QuizAttempts/Show",
        props! { course, quiz, attempt, detail },
    ))
}
