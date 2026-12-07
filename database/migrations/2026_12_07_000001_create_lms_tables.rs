use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("courses", |table| {
            table.id();
            table.string("title");
            table.string("slug").unique();
            table.text("description").nullable();
            table.string("category").default("general");
            table.string("level").default("beginner");
            table.string("thumbnail").nullable();
            table.boolean("is_published").default(true);
            table.timestamps();

            table.index(["category", "level"]);
            table.index("is_published");
        })
        .await?;

    tx.schema()
        .create("modules", |table| {
            table.id();
            table.foreign_id("course_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("description").nullable();
            table.integer("position").default(0);
            table.timestamps();

            table.index(["course_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("lessons", |table| {
            table.id();
            table.foreign_id("module_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("content_type").default("text");
            table.long_text("body").nullable();
            table.string("video_url").nullable();
            table.integer("position").default(0);
            table.integer("duration_minutes").nullable();
            table.boolean("is_preview").default(false);
            table.timestamps();

            table.index(["module_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("enrollments", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("course_id").constrained().cascade_on_delete();
            table.timestamp("completed_at").nullable();
            table.timestamps();

            table.unique(["user_id", "course_id"]);
            table.index("course_id");
        })
        .await?;

    tx.schema()
        .create("lesson_completions", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("lesson_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["user_id", "lesson_id"]);
            table.index("lesson_id");
        })
        .await
}
