use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("quiz_answers", |table| {
            table.text("feedback").nullable();
            table.timestamp("graded_at").nullable();
        })
        .await?;

    tx.schema()
        .create("lesson_comments", |table| {
            table.id();
            table.foreign_id("lesson_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.text("body");
            table.timestamps();

            table.index(["lesson_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("announcements", |table| {
            table.id();
            table
                .foreign_id("course_id")
                .nullable()
                .references("courses")
                .null_on_delete();
            table.string("title");
            table.text("body");
            table.timestamps();

            table.index("course_id");
        })
        .await
}
