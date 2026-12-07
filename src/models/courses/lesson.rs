use laravel::model::{BelongsTo, HasMany, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{LessonAttachment, Module};

#[model]
pub struct Lesson {
    pub id: u64,
    pub module_id: u64,
    pub title: String,
    #[default]
    pub content_type: String,
    pub body: Option<String>,
    pub video_url: Option<String>,
    #[default]
    pub position: i32,
    pub duration_minutes: Option<i32>,
    #[default]
    pub is_preview: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub module: BelongsTo<Module>,
    #[has_many]
    pub attachments: HasMany<LessonAttachment>,
}

#[factory(Lesson)]
pub struct LessonFactory;

impl LessonFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Lesson> {
        create!(Lesson {
            module_id: 1,
            title: fake.sentence(),
            content_type: "text",
            body: fake.paragraph(),
            position: 0,
            is_preview: false,
        })
    }
}
