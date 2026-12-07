use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::models::Course;

#[laravel::query]
pub struct CourseFilters {
    pub q: Option<String>,
    pub category: Option<String>,
    pub level: Option<String>,
}

pub async fn index(Query(filters): Query<CourseFilters>) -> laravel::Result<Page> {
    let mut query = Course::query().filter(Course::is_published.eq(true));

    if let Some(q) = filters.q.as_deref()
        && !q.trim().is_empty()
    {
        query = query.filter(Course::title.contains(q));
    }
    if let Some(category) = filters.category.as_deref()
        && !category.trim().is_empty()
    {
        query = query.filter(Course::category.eq(category));
    }
    if let Some(level) = filters.level.as_deref()
        && !level.trim().is_empty()
    {
        query = query.filter(Course::level.eq(level));
    }

    let courses: Paginator<Course> = query.order_by(Course::id.desc()).paginate(12).await?;

    Ok(inertia::render(
        "Courses/Index",
        props! {
            courses,
            filters => serde_json::json!({
                "q": filters.q,
                "category": filters.category,
                "level": filters.level,
            }),
        },
    ))
}

pub async fn show(course: Course, request: Request) -> laravel::Result<Page> {
    if !course.is_published {
        return Err(laravel::abort(404));
    }

    let modules = crate::models::Module::query()
        .filter(crate::models::Module::course_id.eq(course.id))
        .order_by(crate::models::Module::position.asc())
        .with(crate::models::Module::lessons.query(|lessons| lessons.order_by(crate::models::Lesson::position.asc())))
        .get()
        .await?;

    let total_lessons: usize = modules.iter().map(|m| m.lessons.len()).sum();

    let enrolled: bool = match request.user::<crate::models::User>().await? {
        Some(user) => {
            crate::models::Enrollment::query()
                .filter(
                    crate::models::Enrollment::user_id.eq(user.id) & crate::models::Enrollment::course_id.eq(course.id),
                )
                .exists()
                .await?
        }
        None => false,
    };

    let quizzes = crate::models::Quiz::query()
        .filter(crate::models::Quiz::course_id.eq(course.id) & crate::models::Quiz::is_published.eq(true))
        .order_by(crate::models::Quiz::position.asc())
        .get()
        .await?;

    let announcements = crate::models::Announcement::query()
        .filter(laravel::db::any(vec![
            crate::models::Announcement::course_id.is_null(),
            crate::models::Announcement::course_id.eq(course.id),
        ]))
        .order_by(crate::models::Announcement::id.desc())
        .limit(3)
        .get()
        .await?;

    Ok(inertia::render(
        "Courses/Show",
        props! { course, modules, total_lessons, enrolled, quizzes, announcements },
    ))
}
