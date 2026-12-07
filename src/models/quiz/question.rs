use laravel::model::{BelongsTo, HasMany, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Quiz, QuizAnswer};

#[model]
pub struct QuizQuestion {
    pub id: u64,
    pub quiz_id: u64,
    pub question: String,
    #[default]
    pub question_type: String,
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    #[default]
    pub points: i32,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub quiz: BelongsTo<Quiz>,
    #[has_many(foreign_key = "question_id")]
    pub answers: HasMany<QuizAnswer>,
}

#[factory(QuizQuestion)]
pub struct QuizQuestionFactory;

impl QuizQuestionFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<QuizQuestion> {
        create!(QuizQuestion {
            quiz_id: 1,
            question: fake.sentence(),
            question_type: "multiple_choice",
            points: 10,
            position: 0,
        })
    }
}
