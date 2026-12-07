use laravel::model::{BelongsTo, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Lesson, User};

#[model]
pub struct LessonComment {
    pub id: u64,
    pub lesson_id: u64,
    pub user_id: u64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub lesson: BelongsTo<Lesson>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(LessonComment)]
pub struct LessonCommentFactory;

impl LessonCommentFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<LessonComment> {
        create!(LessonComment {
            lesson_id: 1,
            user_id: 1,
            body: fake.sentence(),
        })
    }
}
