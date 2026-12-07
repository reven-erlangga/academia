use app::models::{Course, Lesson, Module, Quiz, QuizQuestion};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn seed_course() -> laravel::Result<(Course, Module, Lesson)> {
    let course = create!(Course {
        title: "Belajar Rust Dasar",
        slug: format!("belajar-rust-dasar-{}", laravel::now().timestamp()),
        description: "Kelas percobaan.",
        category: "programming",
        level: "beginner",
        is_published: true,
    })
    .await?;

    let module = create!(Module {
        course: &course,
        title: "Modul 1",
        position: 0,
    })
    .await?;

    let lesson = create!(Lesson {
        module: &module,
        title: "Lesson 1",
        content_type: "text",
        body: "Materi percobaan.",
        position: 0,
        is_preview: true,
    })
    .await?;

    Ok((course, module, lesson))
}

#[laravel::test]
async fn katalog_course_bisa_dibuka(app: Application) -> laravel::Result<()> {
    seed_course().await?;

    app.get("/courses")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Courses/Index")
        .has("courses");

    Ok(())
}

#[laravel::test]
async fn dashboard_wajib_login(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn pelajar_bisa_enroll_lalu_selesaikan_lesson(app: Application) -> laravel::Result<()> {
    use app::models::User;

    let user = User::factory().create().await?;
    let (course, _module, lesson) = seed_course().await?;

    // Enroll
    app.post(format!("/courses/{}/enrollments", course.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_database_has(
        "enrollments",
        serde_json::json!({ "user_id": user.id, "course_id": course.id }),
    )
    .await;

    // Buka halaman belajar
    app.get(format!("/courses/{}/lessons/{}", course.id, lesson.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Learn/Show");

    // Tandai selesai
    app.post(format!("/lessons/{}/complete", lesson.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_database_has(
        "lesson_completions",
        serde_json::json!({ "user_id": user.id, "lesson_id": lesson.id }),
    )
    .await;

    // Dashboard menampilkan progress
    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .has("items");

    Ok(())
}

async fn seed_quiz(course: &Course) -> laravel::Result<(Quiz, QuizQuestion, QuizQuestion)> {
    let quiz = create!(Quiz {
        course,
        title: "Kuis Percobaan",
        pass_score: 50,
        position: 0,
        is_published: true,
    })
    .await?;

    let q1 = create!(QuizQuestion {
        quiz: &quiz,
        question: "2 + 2 = ?",
        question_type: "multiple_choice",
        options: serde_json::json!(["3", "4", "5"]),
        correct_answer: "4",
        points: 10,
        position: 0,
    })
    .await?;

    let q2 = create!(QuizQuestion {
        quiz: &quiz,
        question: "Jelaskan gravitasi.",
        question_type: "essay",
        points: 20,
        position: 1,
    })
    .await?;

    Ok((quiz, q1, q2))
}

#[laravel::test]
async fn pelajar_bisa_mengerjakan_quiz_dan_dinilai_otomatis(app: Application) -> laravel::Result<()> {
    use app::models::User;

    let user = User::factory().create().await?;
    let (course, _module, _lesson) = seed_course().await?;
    let (quiz, q1, q2) = seed_quiz(&course).await?;

    // Belum enroll -> daftar quiz dialihkan ke halaman course.
    app.get(format!("/courses/{}/quizzes", course.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(format!("/courses/{}", course.id));

    app.post(format!("/courses/{}/enrollments", course.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.get(format!("/courses/{}/quizzes", course.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Quizzes/Index");

    // Kunci jawaban tidak boleh bocor ke browser.
    app.get(format!("/courses/{}/quizzes/{}", course.id, quiz.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Quizzes/Show")
        .has("questions")
        .missing("questions.0.correct_answer");

    // Submit: PG benar (10 poin) + essay (0, menunggu koreksi guru).
    app.post(format!("/courses/{}/quizzes/{}/attempts", course.id, quiz.id))
        .acting_as(&user)
        .json(serde_json::json!({
            "answers": [
                { "question_id": q1.id, "answer": "4" },
                { "question_id": q2.id, "answer": "Gaya tarik-menarik massa." },
            ]
        }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "quiz_attempts",
        serde_json::json!({ "quiz_id": quiz.id, "user_id": user.id, "score": 10, "max_score": 30 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn guru_bisa_upload_materi_dan_pelajar_bisa_download(app: Application) -> laravel::Result<()> {
    use app::models::User;

    let guru = create!(User {
        name: "Guru",
        email: "guru-test@example.com",
        password: "password",
        role: "guru",
    })
    .await?;
    let pelajar = User::factory().create().await?;
    let (course, _module, lesson) = seed_course().await?;

    // Pelajar tidak boleh upload.
    app.post(format!("/lessons/{}/attachments", lesson.id))
        .acting_as(&pelajar)
        .attach("file", Attachment::fake("materi.pdf", 100))
        .form([("title", "Slide")])
        .await
        .assert_forbidden();

    // Guru boleh upload.
    app.post(format!("/lessons/{}/attachments", lesson.id))
        .acting_as(&guru)
        .attach("file", Attachment::fake("materi.pdf", 100))
        .form([("title", "Slide Pertemuan 1")])
        .await
        .assert_redirect();

    let attachment = app::models::LessonAttachment::query()
        .filter(app::models::LessonAttachment::lesson_id.eq(lesson.id))
        .first()
        .await?
        .expect("attachment tersimpan");

    // Pelajar terdaftar bisa download.
    app.post(format!("/courses/{}/enrollments", course.id))
        .acting_as(&pelajar)
        .await;

    app.get(format!("/attachments/{}/download", attachment.id))
        .acting_as(&pelajar)
        .await
        .assert_ok();

    Ok(())
}
