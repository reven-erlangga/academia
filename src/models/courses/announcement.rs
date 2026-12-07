use laravel::model::{BelongsTo, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Course;

#[model]
pub struct Announcement {
    pub id: u64,
    pub course_id: Option<u64>,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub course: BelongsTo<Option<Course>>,
}

#[factory(Announcement)]
pub struct AnnouncementFactory;

impl AnnouncementFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Announcement> {
        create!(Announcement {
            title: fake.sentence(),
            body: fake.paragraph(),
        })
    }
}
