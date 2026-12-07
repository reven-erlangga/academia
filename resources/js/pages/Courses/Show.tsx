import { Link, router } from '@inertiajs/react';
import { ArrowLeft, Bell, ClipboardList, FileDown, PlayCircle } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AppLayout from '@/layouts/AppLayout';
import type { Announcement, Course, Module, Quiz } from '@/types/lms';

type Props = {
    course: Course;
    modules: Module[];
    total_lessons: number;
    enrolled: boolean;
    quizzes: Quiz[];
    announcements: Announcement[];
};

export default function CourseShow({ course, modules, total_lessons, enrolled, quizzes, announcements }: Props) {
    const firstLesson = modules.flatMap((m) => m.lessons)[0];

    return (
        <AppLayout>
            <Button variant="ghost" size="sm" asChild>
                <Link href="/courses">
                    <ArrowLeft /> Kembali ke katalog
                </Link>
            </Button>

            <div className="mt-3 flex flex-wrap items-start justify-between gap-4">
                <div className="max-w-2xl">
                    <div className="flex gap-2">
                        <Badge variant="secondary">{course.category}</Badge>
                        <Badge variant="outline">{course.level}</Badge>
                        <Badge variant="outline">{total_lessons} lesson</Badge>
                        {quizzes.length > 0 && <Badge variant="outline">{quizzes.length} quiz</Badge>}
                    </div>
                    <h1 className="mt-3 text-3xl font-bold tracking-tight">{course.title}</h1>
                    {course.description && <p className="mt-2 text-muted-foreground">{course.description}</p>}
                </div>
                <Card className="w-full max-w-xs">
                    <CardContent className="pt-6">
                        {enrolled ? (
                            <div className="space-y-3">
                                <p className="text-sm font-medium text-emerald-700">Kamu sudah terdaftar ✓</p>
                                {firstLesson ? (
                                    <Button className="w-full" asChild>
                                        <Link href={`/courses/${course.id}/lessons/${firstLesson.id}`}>
                                            <PlayCircle /> Lanjut belajar
                                        </Link>
                                    </Button>
                                ) : (
                                    <p className="text-sm text-muted-foreground">Materi belum tersedia.</p>
                                )}
                                <Button
                                    variant="ghost"
                                    size="sm"
                                    className="w-full"
                                    onClick={() => router.delete(`/courses/${course.id}/enrollments`)}
                                >
                                    Batalkan pendaftaran
                                </Button>
                                <Button variant="outline" size="sm" className="w-full" asChild>
                                    <Link href={`/courses/${course.id}/grades`}>Lihat nilai saya</Link>
                                </Button>
                            </div>
                        ) : (
                            <div className="space-y-3">
                                <p className="text-sm text-muted-foreground">Belum terdaftar di course ini.</p>
                                <Button
                                    className="w-full"
                                    onClick={() => router.post(`/courses/${course.id}/enrollments`)}
                                >
                                    Daftar sekarang
                                </Button>
                            </div>
                        )}
                    </CardContent>
                </Card>
            </div>

            {announcements.length > 0 && (
                <section className="mt-8 space-y-3">
                    {announcements.map((a) => (
                        <Card key={a.id}>
                            <CardContent className="flex gap-3 pt-6">
                                <Bell className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
                                <div>
                                    <p className="font-medium">{a.title}</p>
                                    <p className="mt-1 text-sm text-muted-foreground whitespace-pre-wrap">{a.body}</p>
                                </div>
                            </CardContent>
                        </Card>
                    ))}
                </section>
            )}

            {quizzes.length > 0 && (
                <section className="mt-8">
                    <div className="mb-3 flex items-center justify-between">
                        <h2 className="font-semibold">Quiz</h2>
                        {enrolled && (
                            <Button variant="outline" size="sm" asChild>
                                <Link href={`/courses/${course.id}/quizzes`}>
                                    <ClipboardList /> Semua quiz
                                </Link>
                            </Button>
                        )}
                    </div>
                    <div className="grid gap-3 sm:grid-cols-2">
                        {quizzes.map((quiz) => (
                            <Card key={quiz.id}>
                                <CardHeader>
                                    <CardTitle className="text-base">{quiz.title}</CardTitle>
                                    {quiz.description && (
                                        <CardDescription className="line-clamp-2">{quiz.description}</CardDescription>
                                    )}
                                </CardHeader>
                                <CardContent>
                                    {enrolled ? (
                                        <Button variant="outline" size="sm" asChild>
                                            <Link href={`/courses/${course.id}/quizzes/${quiz.id}`}>Kerjakan quiz</Link>
                                        </Button>
                                    ) : (
                                        <p className="text-xs text-muted-foreground">
                                            Daftar course untuk mengerjakan quiz.
                                        </p>
                                    )}
                                </CardContent>
                            </Card>
                        ))}
                    </div>
                </section>
            )}

            <h2 className="mt-10 font-semibold">Silabus</h2>
            <div className="mt-3 space-y-4">
                {modules.map((mod, i) => (
                    <Card key={mod.id}>
                        <CardHeader className="border-b border-border pb-3">
                            <p className="text-xs tracking-wide text-muted-foreground uppercase">Modul {i + 1}</p>
                            <CardTitle className="text-base">{mod.title}</CardTitle>
                        </CardHeader>
                        <CardContent className="divide-y divide-border p-0">
                            {mod.lessons.map((lesson, j) => (
                                <div key={lesson.id} className="flex items-center justify-between px-6 py-3 text-sm">
                                    <span>
                                        <span className="text-muted-foreground">{j + 1}. </span>
                                        {lesson.title}
                                        {lesson.duration_minutes && (
                                            <span className="ml-2 text-xs text-muted-foreground">
                                                · {lesson.duration_minutes} mnt
                                            </span>
                                        )}
                                    </span>
                                    {enrolled || lesson.is_preview ? (
                                        <Button variant="link" size="sm" asChild>
                                            <Link href={`/courses/${course.id}/lessons/${lesson.id}`}>
                                                {lesson.is_preview && !enrolled ? (
                                                    <>
                                                        <FileDown /> Preview
                                                    </>
                                                ) : (
                                                    'Buka'
                                                )}
                                            </Link>
                                        </Button>
                                    ) : (
                                        <span className="text-xs text-muted-foreground">Daftar untuk membuka</span>
                                    )}
                                </div>
                            ))}
                        </CardContent>
                    </Card>
                ))}
            </div>
        </AppLayout>
    );
}
