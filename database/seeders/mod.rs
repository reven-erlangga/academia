use laravel::db::seeder;
use laravel::model::create;
use laravel::storage;

use crate::models::{Announcement, Course, Lesson, LessonAttachment, Module, Quiz, QuizQuestion, User};

async fn user(name: &str, email: &str, role: &str) -> laravel::Result<User> {
    if let Some(existing) = User::query().filter(User::email.eq(email)).first().await? {
        return Ok(existing);
    }
    create!(User {
        name,
        email,
        password: "password",
        role,
    })
    .await
}

async fn course_by_slug(slug: &str) -> laravel::Result<Option<Course>> {
    Course::query().filter(Course::slug.eq(slug)).first().await
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    user("Admin Academia", "admin@academia.test", "admin").await?;
    user("Guru Demo", "guru@academia.test", "guru").await?;
    user("Pelajar Demo", "pelajar@academia.test", "pelajar").await?;
    // Akun lama biar yang sudah login tetap bisa dipakai.
    user("Test User", "test@example.com", "pelajar").await?;
    user("Pelajar Demo", "pelajar@example.com", "pelajar").await?;

    seed_dasar_web().await?;
    seed_desain_tailwind().await?;
    seed_python_pemula().await?;
    seed_announcements().await?;

    Ok(())
}

async fn seed_dasar_web() -> laravel::Result<()> {
    if course_by_slug("dasar-pemrograman-web").await?.is_some() {
        return Ok(());
    }

    let course = create!(Course {
        title: "Dasar Pemrograman Web",
        slug: "dasar-pemrograman-web",
        description: "Belajar HTML, CSS, dan JavaScript dari nol sampai bisa bikin halaman interaktif.",
        category: "programming",
        level: "beginner",
        is_published: true,
    })
    .await?;

    let intro = create!(Module {
        course: &course,
        title: "Pengenalan Web",
        description: "Konsep dasar cara kerja web.",
        position: 0,
    })
    .await?;

    create!(Lesson {
        module: &intro,
        title: "Cara kerja browser dan server",
        content_type: "text",
        body: "Browser meminta halaman ke server via HTTP. Server menjawab dengan HTML, CSS, dan JS yang lalu dirender browser.",
        position: 0,
        duration_minutes: 10,
        is_preview: true,
    })
    .await?;

    create!(Lesson {
        module: &intro,
        title: "Setup tools pertama",
        content_type: "text",
        body: "Install editor, buat file index.html pertamamu, dan buka di browser.",
        position: 1,
        duration_minutes: 15,
        is_preview: false,
    })
    .await?;

    let html = create!(Module {
        course: &course,
        title: "HTML Dasar",
        description: "Struktur halaman dengan tag HTML.",
        position: 1,
    })
    .await?;

    create!(Lesson {
        module: &html,
        title: "Tag, elemen, dan atribut",
        content_type: "video",
        body: "Pelajari tag h1, p, a, img, dan cara memakai atribut.",
        video_url: "https://storage.googleapis.com/gtv-videos-bucket/sample/ForBiggerBlazes.mp4",
        position: 0,
        duration_minutes: 20,
        is_preview: false,
    })
    .await?;

    let quiz = create!(Quiz {
        course: &course,
        title: "Kuis Modul 1: Pengenalan Web",
        description: "Uji pemahamanmu tentang cara kerja web.",
        pass_score: 70,
        position: 0,
        is_published: true,
    })
    .await?;

    create!(QuizQuestion {
        quiz: &quiz,
        question: "Apa kepanjangan dari HTTP?",
        question_type: "multiple_choice",
        options: serde_json::json!([
            "HyperText Transfer Protocol",
            "HighText Transfer Program",
            "Hyperlink Text Transmission Process"
        ]),
        correct_answer: "HyperText Transfer Protocol",
        points: 10,
        position: 0,
    })
    .await?;

    create!(QuizQuestion {
        quiz: &quiz,
        question: "Browser merender HTML menjadi halaman visual. Benar atau salah?",
        question_type: "true_false",
        options: serde_json::json!(["Benar", "Salah"]),
        correct_answer: "Benar",
        points: 10,
        position: 1,
    })
    .await?;

    create!(QuizQuestion {
        quiz: &quiz,
        question: "Jelaskan dengan bahasamu sendiri perbedaan frontend dan backend.",
        question_type: "essay",
        points: 20,
        position: 2,
    })
    .await?;

    Ok(())
}

async fn seed_desain_tailwind() -> laravel::Result<()> {
    if course_by_slug("desain-ui-dengan-tailwind").await?.is_some() {
        return Ok(());
    }

    let course = create!(Course {
        title: "Desain UI dengan Tailwind",
        slug: "desain-ui-dengan-tailwind",
        description: "Bikin tampilan rapi dan responsif dengan utility classes.",
        category: "design",
        level: "beginner",
        is_published: true,
    })
    .await?;

    let mod1 = create!(Module {
        course: &course,
        title: "Mulai Tailwind",
        position: 0,
    })
    .await?;

    create!(Lesson {
        module: &mod1,
        title: "Utility-first mindset",
        content_type: "text",
        body: "Lupakan CSS panjang. Satu class, satu gaya. Rangkai jadi layout.",
        position: 0,
        duration_minutes: 12,
        is_preview: true,
    })
    .await?;

    Ok(())
}

async fn seed_python_pemula() -> laravel::Result<()> {
    if course_by_slug("python-untuk-pemula").await?.is_some() {
        return Ok(());
    }

    let course = create!(Course {
        title: "Python untuk Pemula",
        slug: "python-untuk-pemula",
        description: "Belajar Python dari nol: instalasi, sintaks dasar, sampai bisa bikin program sendiri. Dilengkapi video, materi unduhan, dan kuis.",
        category: "programming",
        level: "beginner",
        is_published: true,
    })
    .await?;

    // --- Modul 1: Mulai dari Nol ---
    let mulai = create!(Module {
        course: &course,
        title: "Mulai dari Nol",
        description: "Persiapan dan program Python pertamamu.",
        position: 0,
    })
    .await?;

    create!(Lesson {
        module: &mulai,
        title: "Selamat datang di kelas Python",
        content_type: "text",
        body: "Di kelas ini kamu akan belajar Python dari nol.\n\nCara belajar yang disarankan:\n1. Tonton video tiap lesson sampai selesai.\n2. Praktikkan setiap contoh kode di komputermu.\n3. Unduh materi ringkasan kalau tersedia.\n4. Kerjakan kuis di akhir untuk menguji pemahamanmu (nilai lulus 70).",
        position: 0,
        duration_minutes: 5,
        is_preview: true,
    })
    .await?;

    create!(Lesson {
        module: &mulai,
        title: "Instalasi Python dan VS Code",
        content_type: "video",
        body: "Langkah instalasi:\n1. Unduh Python terbaru dari python.org (centang 'Add Python to PATH' saat instal di Windows).\n2. Install Visual Studio Code dari code.visualstudio.com.\n3. Install ekstensi Python di VS Code.\n4. Cek instalasi dengan perintah: python --version",
        video_url: "https://storage.googleapis.com/gtv-videos-bucket/sample/ForBiggerBlazes.mp4",
        position: 1,
        duration_minutes: 15,
        is_preview: false,
    })
    .await?;

    create!(Lesson {
        module: &mulai,
        title: "Program Python pertamamu",
        content_type: "text",
        body: "Buka terminal dan ketik:\n\npython\n\nLalu tulis:\n\nprint(\"Halo, Python!\")\n\nFungsi print() menampilkan teks ke layar. Teks diapit tanda kutip disebut string.\n\nCoba ubah teksnya dengan namamu, lalu jalankan lagi. Selamat, kamu baru saja menulis program Python!",
        position: 2,
        duration_minutes: 10,
        is_preview: false,
    })
    .await?;

    // --- Modul 2: Dasar-Dasar Python ---
    let dasar = create!(Module {
        course: &course,
        title: "Dasar-Dasar Python",
        description: "Variabel, percabangan, perulangan, dan fungsi.",
        position: 1,
    })
    .await?;

    let variabel = create!(Lesson {
        module: &dasar,
        title: "Variabel dan tipe data",
        content_type: "video",
        body: "Variabel adalah wadah untuk menyimpan nilai.\n\nnama = \"Budi\"\numur = 20\ntinggi = 170.5\nlulus = True\n\nTipe data utama: str (teks), int (bilangan bulat), float (desimal), bool (True/False), list, dan dict.\n\nGunakan type() untuk mengecek tipe data, misal: type(umur).",
        video_url: "https://storage.googleapis.com/gtv-videos-bucket/sample/ForBiggerEscapes.mp4",
        position: 0,
        duration_minutes: 20,
        is_preview: false,
    })
    .await?;

    seed_attachment(
        &variabel,
        "Ringkasan tipe data Python",
        "materials/ringkasan-tipe-data-python.txt",
        "RINGKASAN TIPE DATA PYTHON\n==========================\n\n1. str   : teks, contoh \"Halo\" — pakai tanda kutip.\n2. int   : bilangan bulat, contoh 20, -3, 0.\n3. float : desimal, contoh 3.14, 170.5.\n4. bool  : True atau False (huruf kapital!).\n5. list  : kumpulan berurutan, contoh [1, 2, 3] atau [\"a\", 1, True].\n6. dict  : pasangan kunci-nilai, contoh {\"nama\": \"Budi\", \"umur\": 20}.\n\nCek tipe: type(nilai)\nUbah tipe: int(\"20\"), str(20), float(3).\n",
    )
    .await?;

    create!(Lesson {
        module: &dasar,
        title: "Percabangan if-else",
        content_type: "video",
        body: "Program bisa mengambil keputusan dengan if.\n\nnilai = 80\nif nilai >= 70:\n    print(\"Lulus\")\nelse:\n    print(\"Belum lulus\")\n\nPerhatikan indentasi (spasi di depan) — Python memakainya untuk menandai blok kode.\nTambahan: elif untuk kondisi bertingkat.",
        video_url: "https://storage.googleapis.com/gtv-videos-bucket/sample/ForBiggerFun.mp4",
        position: 1,
        duration_minutes: 18,
        is_preview: false,
    })
    .await?;

    create!(Lesson {
        module: &dasar,
        title: "Perulangan for dan while",
        content_type: "video",
        body: "Perulangan mengerjakan sesuatu berkali-kali.\n\nfor i in range(5):\n    print(i)\n\nwhile untuk mengulang selama kondisi benar:\n\nangka = 1\nwhile angka <= 3:\n    print(angka)\n    angka += 1\n\nHati-hati infinite loop pada while: pastikan kondisinya bisa menjadi False.",
        video_url: "https://storage.googleapis.com/gtv-videos-bucket/sample/ForBiggerJoyrides.mp4",
        position: 2,
        duration_minutes: 20,
        is_preview: false,
    })
    .await?;

    let fungsi = create!(Lesson {
        module: &dasar,
        title: "Fungsi: tulis sekali, pakai berkali-kali",
        content_type: "text",
        body: "Fungsi membungkus kode agar bisa dipakai ulang.\n\ndef sapa(nama):\n    print(f\"Halo, {nama}!\")\n\nsapa(\"Budi\")\nsapa(\"Ani\")\n\nFungsi bisa mengembalikan nilai dengan return:\n\ndef luas_persegi(panjang, lebar):\n    return panjang * lebar\n\nprint(luas_persegi(4, 5))  # 20",
        position: 3,
        duration_minutes: 15,
        is_preview: false,
    })
    .await?;

    seed_attachment(
        &fungsi,
        "Cheatsheet fungsi Python",
        "materials/cheatsheet-fungsi-python.txt",
        "CHEATSHEET FUNGSI PYTHON\n========================\n\nDefinisi:\n  def nama_fungsi(param1, param2):\n      ...isi...\n      return hasil\n\nContoh:\n  def tambah(a, b):\n      return a + b\n\n  print(tambah(2, 3))  # 5\n\nAturan:\n- Nama fungsi huruf kecil, pisahkan kata dengan _.\n- Parameter boleh punya nilai default: def sapa(nama=\"Teman\").\n- return mengakhiri fungsi dan mengembalikan nilai.\n- Tanpa return, fungsi mengembalikan None.\n",
    )
    .await?;

    // --- Kuis ---
    let quiz = create!(Quiz {
        course: &course,
        title: "Kuis Dasar Python",
        description: "Uji pemahamanmu tentang variabel, percabangan, perulangan, dan fungsi. Nilai lulus 70.",
        pass_score: 70,
        position: 0,
        is_published: true,
    })
    .await?;

    create!(QuizQuestion {
        quiz: &quiz,
        question: "Fungsi bawaan Python untuk menampilkan output ke layar adalah...",
        question_type: "multiple_choice",
        options: serde_json::json!(["print()", "echo()", "console.log()", "tampilkan()"]),
        correct_answer: "print()",
        points: 20,
        position: 0,
    })
    .await?;

    create!(QuizQuestion {
        quiz: &quiz,
        question: "Tipe data dari nilai 3.14 adalah...",
        question_type: "multiple_choice",
        options: serde_json::json!(["int", "float", "str", "bool"]),
        correct_answer: "float",
        points: 20,
        position: 1,
    })
    .await?;

    create!(QuizQuestion {
        quiz: &quiz,
        question: "List di Python bisa menampung tipe data yang berbeda-beda. Benar atau salah?",
        question_type: "true_false",
        options: serde_json::json!(["Benar", "Salah"]),
        correct_answer: "Benar",
        points: 20,
        position: 2,
    })
    .await?;

    create!(QuizQuestion {
        quiz: &quiz,
        question: "Keyword yang dipakai untuk mendefinisikan fungsi di Python adalah...",
        question_type: "multiple_choice",
        options: serde_json::json!(["function", "def", "fun", "define"]),
        correct_answer: "def",
        points: 20,
        position: 3,
    })
    .await?;

    create!(QuizQuestion {
        quiz: &quiz,
        question: "Buatlah fungsi luas_persegi(panjang, lebar) yang mengembalikan luas persegi panjang, lalu jelaskan cara memanggilnya.",
        question_type: "essay",
        points: 20,
        position: 4,
    })
    .await?;

    Ok(())
}

async fn seed_attachment(lesson: &Lesson, title: &str, path: &str, contents: &str) -> laravel::Result<()> {
    let exists = LessonAttachment::query()
        .filter(LessonAttachment::file_path.eq(path))
        .exists()
        .await?;
    if exists {
        return Ok(());
    }

    storage::put(path, contents).await?;

    create!(LessonAttachment {
        lesson,
        title,
        file_path: path,
        original_name: path.rsplit('/').next().unwrap_or(path),
        mime_type: "text/plain",
        size_bytes: contents.len() as i64,
    })
    .await?;

    Ok(())
}

async fn seed_announcements() -> laravel::Result<()> {
    if !Announcement::query()
        .filter(Announcement::title.eq("Selamat datang di Academia!"))
        .exists()
        .await?
    {
        create!(Announcement {
            title: "Selamat datang di Academia!",
            body: "Jelajahi katalog, daftar course favoritmu, dan selesaikan materi + quiz untuk mendapatkan sertifikat.",
        })
        .await?;
    }

    if let Some(course) = course_by_slug("python-untuk-pemula").await? {
        let exists = Announcement::query()
            .filter(Announcement::course_id.eq(course.id) & Announcement::title.eq("Jadwal rilis modul baru"))
            .exists()
            .await?;
        if !exists {
            create!(Announcement {
                course: &course,
                title: "Jadwal rilis modul baru",
                body: "Modul praktik mini-project Python akan rilis minggu depan. Selesaikan Kuis Dasar Python dulu biar siap!",
            })
            .await?;
        }
    }

    Ok(())
}
