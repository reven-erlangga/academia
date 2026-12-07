use laravel::model::{BelongsTo, HasMany, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Course;

pub mod answer;
pub mod attempt;
pub mod question;

pub use answer::{QuizAnswer, QuizAnswerFactory};
pub use attempt::{QuizAttempt, QuizAttemptFactory};
pub use question::{QuizQuestion, QuizQuestionFactory};

#[model]
pub struct Quiz {
    pub id: u64,
    pub course_id: u64,
    pub title: String,
    pub description: Option<String>,
    pub time_limit_minutes: Option<i32>,
    #[default]
    pub pass_score: i32,
    #[default]
    pub position: i32,
    #[default]
    pub is_published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub course: BelongsTo<Course>,
    #[has_many]
    pub questions: HasMany<QuizQuestion>,
    #[has_many]
    pub attempts: HasMany<QuizAttempt>,
}

#[factory(Quiz)]
pub struct QuizFactory;

impl QuizFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Quiz> {
        create!(Quiz {
            course_id: 1,
            title: fake.sentence(),
            position: 0,
            is_published: true,
        })
    }
}
