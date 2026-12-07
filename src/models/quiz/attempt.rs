use laravel::model::{BelongsTo, HasMany, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Quiz, QuizAnswer, User};

#[model]
pub struct QuizAttempt {
    pub id: u64,
    pub quiz_id: u64,
    pub user_id: u64,
    #[default]
    pub score: i32,
    #[default]
    pub max_score: i32,
    #[default]
    pub passed: bool,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub quiz: BelongsTo<Quiz>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many(foreign_key = "attempt_id")]
    pub answers: HasMany<QuizAnswer>,
}

#[factory(QuizAttempt)]
pub struct QuizAttemptFactory;

impl QuizAttemptFactory {
    fn definition(_fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<QuizAttempt> {
        create!(QuizAttempt { quiz_id: 1, user_id: 1 })
    }
}
