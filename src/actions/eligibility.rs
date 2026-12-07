use laravel::prelude::*;

use crate::models::{Enrollment, Lesson, LessonCompletion, Quiz, QuizAttempt};

pub struct Eligibility {
    pub total_lessons: u64,
    pub completed_lessons: u64,
    pub quizzes_passed: u64,
    pub quizzes_total: u64,
}

impl Eligibility {
    pub fn lessons_done(&self) -> bool {
        self.total_lessons > 0 && self.completed_lessons >= self.total_lessons
    }

    pub fn quizzes_done(&self) -> bool {
        self.quizzes_passed >= self.quizzes_total
    }

    pub fn eligible(&self) -> bool {
        self.lessons_done() && self.quizzes_done()
    }
}

pub async fn enrollment_of(user_id: u64, course_id: u64) -> laravel::Result<bool> {
    Enrollment::query()
        .filter(Enrollment::user_id.eq(user_id) & Enrollment::course_id.eq(course_id))
        .exists()
        .await
}

pub async fn check(user_id: u64, course_id: u64) -> laravel::Result<Eligibility> {
    let modules = crate::models::Module::query()
        .filter(crate::models::Module::course_id.eq(course_id))
        .with(crate::models::Module::lessons.query(|lessons| lessons.order_by(Lesson::position.asc())))
        .get()
        .await?;

    let lesson_ids: Vec<u64> = modules.iter().flat_map(|m| m.lessons.iter().map(|l| l.id)).collect();

    let completed: Vec<u64> = if lesson_ids.is_empty() {
        Vec::new()
    } else {
        LessonCompletion::query()
            .filter(LessonCompletion::user_id.eq(user_id))
            .pluck(LessonCompletion::lesson_id)
            .await?
    };
    let completed_lessons = lesson_ids.iter().filter(|id| completed.contains(id)).count() as u64;

    let quizzes = Quiz::query()
        .filter(Quiz::course_id.eq(course_id) & Quiz::is_published.eq(true))
        .get()
        .await?;

    let mut quizzes_passed = 0u64;
    for quiz in &quizzes {
        let passed = QuizAttempt::query()
            .filter(QuizAttempt::quiz_id.eq(quiz.id) & QuizAttempt::user_id.eq(user_id) & QuizAttempt::passed.eq(true))
            .exists()
            .await?;
        if passed {
            quizzes_passed += 1;
        }
    }

    Ok(Eligibility {
        total_lessons: lesson_ids.len() as u64,
        completed_lessons,
        quizzes_passed,
        quizzes_total: quizzes.len() as u64,
    })
}
