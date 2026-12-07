use app::models::{Course, Lesson, LessonComment, Module, Quiz, QuizQuestion, User};
use laravel::auth::ResetPasswordEmail;
use laravel::http::client::Attachment;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn guru() -> laravel::Result<User> {
    create!(User {
        name: "Guru",
        email: format!("guru-{}@test.dev", laravel::now().timestamp()),
        password: "password",
        role: "guru",
    })
    .await
}

async fn pelajar() -> laravel::Result<User> {
    User::factory().create().await
}

async fn seed_course() -> laravel::Result<(Course, Module, Lesson, Quiz, QuizQuestion, QuizQuestion)> {
    let course = create!(Course {
        title: "Kelas Round 2",
        slug: format!("kelas-round-2-{}", laravel::now().timestamp()),
        description: "Kelas percobaan round 2.",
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
        body: "Materi.",
        position: 0,
        is_preview: true,
    })
    .await?;

    let quiz = create!(Quiz {
        course: &course,
        title: "Kuis 1",
        pass_score: 50,
        position: 0,
        is_published: true,
    })
    .await?;

    let pg = create!(QuizQuestion {
        quiz: &quiz,
        question: "2 + 2?",
        question_type: "multiple_choice",
        options: serde_json::json!(["3", "4"]),
        correct_answer: "4",
        points: 10,
        position: 0,
    })
    .await?;

    let essay = create!(QuizQuestion {
        quiz: &quiz,
        question: "Jelaskan.",
        question_type: "essay",
        points: 20,
        position: 1,
    })
    .await?;

    Ok((course, module, lesson, quiz, pg, essay))
}

async fn enroll(app: &Application, user: &User, course_id: u64) {
    app.post(format!("/courses/{course_id}/enrollments"))
        .acting_as(user)
        .await
        .assert_redirect();
}

#[laravel::test]
async fn rekap_nilai_hanya_untuk_peserta(app: Application) -> laravel::Result<()> {
    let user = pelajar().await?;
    let outsider = pelajar().await?;
    let (course, _, _, _, _, _) = seed_course().await?;

    app.get(format!("/courses/{}/grades", course.id))
        .await
        .assert_redirect_to("/login");

    app.get(format!("/courses/{}/grades", course.id))
        .acting_as(&outsider)
        .await
        .assert_forbidden();

    enroll(&app, &user, course.id).await;
    app.get(format!("/courses/{}/grades", course.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Grades/Show")
        .has("quizzes");

    Ok(())
}

#[laravel::test]
async fn pelajar_bisa_update_profil_dan_password(app: Application) -> laravel::Result<()> {
    let user = pelajar().await?;

    app.get("/profile").await.assert_redirect_to("/login");

    app.put("/profile")
        .acting_as(&user)
        .form([("name", "Nama Baru")])
        .await
        .assert_redirect();

    app.assert_database_has("users", serde_json::json!({ "id": user.id, "name": "Nama Baru" }))
        .await;

    app.put("/profile/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "password-baru-123"),
            ("password_confirmation", "password-baru-123"),
        ])
        .await
        .assert_redirect();

    // Password lama tidak bisa dipakai login, yang baru bisa.
    app.post("/logout").acting_as(&user).await;
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["email"]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password-baru-123")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn reset_password_lewat_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = pelajar().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    let token = emails[0].mailable().token.clone();

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "reset-12345"),
            ("password_confirmation", "reset-12345"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "reset-12345")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn guru_bisa_koreksi_essay_dan_nilai_dihitung_ulang(app: Application) -> laravel::Result<()> {
    let teacher = guru().await?;
    let student = pelajar().await?;
    let (course, _, _, quiz, pg, essay) = seed_course().await?;
    enroll(&app, &student, course.id).await;

    // Pelajar mengerjakan: PG benar (10) + essay (0 dulu).
    app.post(format!("/courses/{}/quizzes/{}/attempts", course.id, quiz.id))
        .acting_as(&student)
        .json(serde_json::json!({
            "answers": [
                { "question_id": pg.id, "answer": "4" },
                { "question_id": essay.id, "answer": "Karena gaya." },
            ]
        }))
        .await
        .assert_redirect();

    let attempt = app::models::QuizAttempt::query()
        .filter(app::models::QuizAttempt::quiz_id.eq(quiz.id))
        .first()
        .await?
        .expect("attempt tersimpan");
    assert_eq!(attempt.score, 10);
    assert!(!attempt.passed);

    // Pelajar tidak boleh buka halaman koreksi.
    app.get(format!("/courses/{}/quizzes/{}/grading", course.id, quiz.id))
        .acting_as(&student)
        .await
        .assert_forbidden();

    // Guru melihat daftar + memberi nilai essay 18 + feedback.
    app.get(format!("/courses/{}/quizzes/{}/grading", course.id, quiz.id))
        .acting_as(&teacher)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Grading/Index");

    app.post(format!(
        "/courses/{}/quizzes/{}/grading/{}",
        course.id, quiz.id, attempt.id
    ))
    .acting_as(&teacher)
    .json(serde_json::json!({
        "grades": [{ "question_id": essay.id, "points": 18, "feedback": "Bagus, kurang contoh." }]
    }))
    .await
    .assert_redirect();

    let attempt = app::models::QuizAttempt::find_or_fail(attempt.id).await?;
    assert_eq!(attempt.score, 28);
    assert!(attempt.passed);

    app.assert_database_has(
        "quiz_answers",
        serde_json::json!({
            "attempt_id": attempt.id,
            "question_id": essay.id,
            "points_earned": 18,
        }),
    )
    .await;

    // Feedback terlihat di halaman hasil pelajar.
    app.get(format!("/quiz-attempts/{}", attempt.id))
        .acting_as(&student)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn sertifikat_hanya_untuk_yang_lulus(app: Application) -> laravel::Result<()> {
    let student = pelajar().await?;
    let (course, _, lesson, quiz, pg, _) = seed_course().await?;
    enroll(&app, &student, course.id).await;

    // Belum selesai semua -> dialihkan ke rekap nilai.
    app.get(format!("/courses/{}/certificate", course.id))
        .acting_as(&student)
        .await
        .assert_redirect_to(format!("/courses/{}/grades", course.id));

    // Selesaikan lesson + luluskan quiz (PG saja, essay tidak ada di quiz ini? ada essay 20 poin).
    app.post(format!("/lessons/{}/complete", lesson.id))
        .acting_as(&student)
        .await;
    app.post(format!("/courses/{}/quizzes/{}/attempts", course.id, quiz.id))
        .acting_as(&student)
        .json(serde_json::json!({
            "answers": [{ "question_id": pg.id, "answer": "4" }]
        }))
        .await;

    // max 30 (10 PG + 20 essay), skor 10 -> 33% < 50 -> belum lulus -> masih redirect.
    app.get(format!("/courses/{}/certificate", course.id))
        .acting_as(&student)
        .await
        .assert_redirect_to(format!("/courses/{}/grades", course.id));

    Ok(())
}

#[laravel::test]
async fn diskusi_bisa_ditulis_dan_dihapus(app: Application) -> laravel::Result<()> {
    let student = pelajar().await?;
    let outsider = pelajar().await?;
    let (course, _, lesson, _, _, _) = seed_course().await?;

    // Bukan peserta dan bukan preview-guard: lesson ini preview, jadi outsider boleh komen? preview boleh.
    enroll(&app, &student, course.id).await;
    app.post(format!("/lessons/{}/comments", lesson.id))
        .acting_as(&student)
        .form([("body", "Kak, ini maksudnya gimana?")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "lesson_comments",
        serde_json::json!({ "lesson_id": lesson.id, "user_id": student.id }),
    )
    .await;

    let comment = LessonComment::query()
        .filter(LessonComment::lesson_id.eq(lesson.id))
        .first()
        .await?
        .expect("komentar tersimpan");

    // Orang lain tidak bisa hapus.
    app.delete(format!("/comments/{}", comment.id))
        .acting_as(&outsider)
        .await
        .assert_forbidden();

    // Pemilik bisa hapus.
    app.delete(format!("/comments/{}", comment.id))
        .acting_as(&student)
        .await
        .assert_redirect();

    app.assert_database_missing("lesson_comments", serde_json::json!({ "id": comment.id }))
        .await;

    // Upload materi tetap butuh guru (regresi round 1).
    app.post(format!("/lessons/{}/attachments", lesson.id))
        .acting_as(&student)
        .attach("file", Attachment::fake("x.pdf", 10))
        .form([("title", "X")])
        .await
        .assert_forbidden();

    Ok(())
}
