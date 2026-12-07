use laravel::model::{BelongsTo, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Lesson, User};

#[model]
pub struct LessonCompletion {
    pub id: u64,
    pub user_id: u64,
    pub lesson_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub lesson: BelongsTo<Lesson>,
}

#[factory(LessonCompletion)]
pub struct LessonCompletionFactory;

impl LessonCompletionFactory {
    fn definition(_fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<LessonCompletion> {
        create!(LessonCompletion {
            user_id: 1,
            lesson_id: 1,
        })
    }
}
