use laravel::model::{BelongsTo, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Lesson;

#[model]
pub struct LessonAttachment {
    pub id: u64,
    pub lesson_id: u64,
    pub title: String,
    pub file_path: String,
    pub original_name: String,
    pub mime_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub lesson: BelongsTo<Lesson>,
}

#[factory(LessonAttachment)]
pub struct LessonAttachmentFactory;

impl LessonAttachmentFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<LessonAttachment> {
        create!(LessonAttachment {
            lesson_id: 1,
            title: fake.sentence(),
            file_path: "materials/contoh.pdf",
            original_name: "contoh.pdf",
        })
    }
}
