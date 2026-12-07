import { Link } from '@inertiajs/react';
import { Bell, CircleAlert } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Progress } from '@/components/ui/progress';
import AppLayout from '@/layouts/AppLayout';
import type { Announcement, Course } from '@/types/lms';

type Item = {
    course: Course;
    progress: number;
    total_lessons: number;
    completed_lessons: number;
    continue_lesson_id?: number | null;
};

type Attention = {
    course_id: number;
    course_title: string;
    quiz_id: number;
    quiz_title: string;
};

type Props = { items: Item[]; announcements: Announcement[]; attention: Attention[] };

export default function Dashboard({ items, announcements, attention }: Props) {
    return (
        <AppLayout>
            <div className="flex items-end justify-between">
                <div>
                    <h1 className="text-2xl font-bold tracking-tight">Dashboard Belajar</h1>
                    <p className="text-sm text-muted-foreground">{items.length} course sedang kamu ikuti.</p>
                </div>
                <Button asChild>
                    <Link href="/courses">+ Ambil course</Link>
                </Button>
            </div>

            {attention.length > 0 && (
                <Card className="mt-6 border-amber-300 bg-amber-50">
                    <CardHeader>
                        <CardTitle className="flex items-center gap-2 text-base text-amber-900">
                            <CircleAlert className="size-4" /> Perlu perhatian
                        </CardTitle>
                    </CardHeader>
                    <CardContent>
                        <ul className="space-y-2 text-sm text-amber-900">
                            {attention.map((a) => (
                                <li key={`${a.course_id}-${a.quiz_id}`}>
                                    Quiz{' '}
                                    <Link
                                        href={`/courses/${a.course_id}/quizzes/${a.quiz_id}`}
                                        className="font-medium underline underline-offset-4"
                                    >
                                        {a.quiz_title}
                                    </Link>{' '}
                                    di {a.course_title} belum lulus.
                                </li>
                            ))}
                        </ul>
                    </CardContent>
                </Card>
            )}

            {announcements.length > 0 && (
                <div className="mt-6 space-y-3">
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
                </div>
            )}

            {items.length === 0 ? (
                <Card className="mt-6 border-dashed">
                    <CardContent className="p-12 text-center">
                        <p className="font-medium">Belum ada course yang diikuti.</p>
                        <p className="mt-1 text-sm text-muted-foreground">
                            Jelajahi katalog dan daftar course pertamamu.
                        </p>
                        <Button className="mt-4" asChild>
                            <Link href="/courses">Lihat katalog</Link>
                        </Button>
                    </CardContent>
                </Card>
            ) : (
                <div className="mt-6 grid gap-4 sm:grid-cols-2">
                    {items.map((item) => (
                        <Card key={item.course.id}>
                            <CardHeader>
                                <div className="flex gap-2">
                                    <Badge variant="secondary">{item.course.category}</Badge>
                                    <Badge variant="outline">{item.course.level}</Badge>
                                </div>
                                <CardTitle className="mt-2">{item.course.title}</CardTitle>
                            </CardHeader>
                            <CardContent>
                                <div className="flex items-center gap-2">
                                    <Progress value={item.progress} className="flex-1" />
                                    <span className="text-xs text-muted-foreground tabular-nums">
                                        {item.completed_lessons}/{item.total_lessons} · {item.progress}%
                                    </span>
                                </div>
                                <div className="mt-4 flex flex-wrap gap-2">
                                    <Button variant="outline" size="sm" asChild>
                                        <Link href={`/courses/${item.course.id}`}>Silabus</Link>
                                    </Button>
                                    <Button variant="outline" size="sm" asChild>
                                        <Link href={`/courses/${item.course.id}/grades`}>Nilai</Link>
                                    </Button>
                                    {item.continue_lesson_id && (
                                        <Button size="sm" asChild>
                                            <Link
                                                href={`/courses/${item.course.id}/lessons/${item.continue_lesson_id}`}
                                            >
                                                Lanjutkan →
                                            </Link>
                                        </Button>
                                    )}
                                </div>
                            </CardContent>
                        </Card>
                    ))}
                </div>
            )}
        </AppLayout>
    );
}
