use laravel::model::{BelongsTo, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{QuizAttempt, QuizQuestion};

#[model]
pub struct QuizAnswer {
    pub id: u64,
    pub attempt_id: u64,
    pub question_id: u64,
    pub answer: Option<String>,
    pub feedback: Option<String>,
    pub graded_at: Option<Timestamp>,
    #[default]
    pub is_correct: bool,
    #[default]
    pub points_earned: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "attempt_id")]
    pub attempt: BelongsTo<QuizAttempt>,
    #[belongs_to(foreign_key = "question_id")]
    pub question: BelongsTo<QuizQuestion>,
}

#[factory(QuizAnswer)]
pub struct QuizAnswerFactory;

impl QuizAnswerFactory {
    fn definition(_fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<QuizAnswer> {
        create!(QuizAnswer {
            attempt_id: 1,
            question_id: 1,
        })
    }
}
