use laravel::model::{BelongsTo, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Course, User};

#[model]
pub struct Enrollment {
    pub id: u64,
    pub user_id: u64,
    pub course_id: u64,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub course: BelongsTo<Course>,
}

#[factory(Enrollment)]
pub struct EnrollmentFactory;

impl EnrollmentFactory {
    fn definition(_fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Enrollment> {
        create!(Enrollment {
            user_id: 1,
            course_id: 1,
        })
    }
}
