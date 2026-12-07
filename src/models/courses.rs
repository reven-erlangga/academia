use laravel::model::{HasMany, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Quiz;

pub mod announcement;
pub mod attachment;
pub mod comment;
pub mod completion;
pub mod enrollment;
pub mod lesson;
pub mod module;

pub use announcement::{Announcement, AnnouncementFactory};
pub use attachment::{LessonAttachment, LessonAttachmentFactory};
pub use comment::{LessonComment, LessonCommentFactory};
pub use completion::{LessonCompletion, LessonCompletionFactory};
pub use enrollment::{Enrollment, EnrollmentFactory};
pub use lesson::{Lesson, LessonFactory};
pub use module::{Module, ModuleFactory};

#[model]
pub struct Course {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub category: String,
    #[default]
    pub level: String,
    pub thumbnail: Option<String>,
    #[default]
    pub is_published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub modules: HasMany<Module>,
    #[has_many]
    pub enrollments: HasMany<Enrollment>,
    #[has_many]
    pub quizzes: HasMany<Quiz>,
}

#[factory(Course)]
pub struct CourseFactory;

impl CourseFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Course> {
        let title: String = format!("{} {}", fake.words(2), fake.word());
        let slug: String = format!(
            "{}-{}",
            title.to_lowercase().replace(' ', "-"),
            fake.unique().number(1000..=9999i32)
        );
        create!(Course {
            title,
            slug,
            description: fake.sentence(),
            category: "general",
            level: "beginner",
            is_published: true,
        })
    }
}
