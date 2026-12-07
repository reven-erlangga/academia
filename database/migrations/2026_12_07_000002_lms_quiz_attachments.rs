use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("pelajar");
        })
        .await?;

    tx.schema()
        .create("quizzes", |table| {
            table.id();
            table.foreign_id("course_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("description").nullable();
            table.integer("time_limit_minutes").nullable();
            table.integer("pass_score").default(70);
            table.integer("position").default(0);
            table.boolean("is_published").default(true);
            table.timestamps();

            table.index(["course_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("quiz_questions", |table| {
            table.id();
            table.foreign_id("quiz_id").constrained().cascade_on_delete();
            table.text("question");
            table.string("question_type").default("multiple_choice");
            table.json("options").nullable();
            table.string("correct_answer").nullable();
            table.integer("points").default(10);
            table.integer("position").default(0);
            table.timestamps();

            table.index(["quiz_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("quiz_attempts", |table| {
            table.id();
            table.foreign_id("quiz_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.integer("score").default(0);
            table.integer("max_score").default(0);
            table.boolean("passed").default(false);
            table.timestamp("completed_at").nullable();
            table.timestamps();

            table.index(["quiz_id", "user_id"]);
        })
        .await?;

    tx.schema()
        .create("quiz_answers", |table| {
            table.id();
            table
                .foreign_id("attempt_id")
                .references("quiz_attempts")
                .cascade_on_delete();
            table
                .foreign_id("question_id")
                .references("quiz_questions")
                .cascade_on_delete();
            table.text("answer").nullable();
            table.boolean("is_correct").default(false);
            table.integer("points_earned").default(0);
            table.timestamps();

            table.unique(["attempt_id", "question_id"]);
        })
        .await?;

    tx.schema()
        .create("lesson_attachments", |table| {
            table.id();
            table.foreign_id("lesson_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("file_path");
            table.string("original_name");
            table.string("mime_type").nullable();
            table.big_integer("size_bytes").nullable();
            table.timestamps();

            table.index("lesson_id");
        })
        .await
}
