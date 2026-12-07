use laravel::model::{BelongsTo, HasMany, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Course, Lesson};

#[model]
pub struct Module {
    pub id: u64,
    pub course_id: u64,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub course: BelongsTo<Course>,
    #[has_many]
    pub lessons: HasMany<Lesson>,
}

#[factory(Module)]
pub struct ModuleFactory;

impl ModuleFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Module> {
        create!(Module {
            course_id: 1,
            title: fake.sentence(),
            position: 0,
        })
    }
}
