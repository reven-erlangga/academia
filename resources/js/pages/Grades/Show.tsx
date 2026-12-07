import { Link } from '@inertiajs/react';
import { ArrowLeft, Award, BadgeCheck } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Progress } from '@/components/ui/progress';
import AppLayout from '@/layouts/AppLayout';
import type { Course, Quiz } from '@/types/lms';

type QuizRow = {
    quiz: Quiz;
    attempt_count: number;
    best_score?: number | null;
    passed: boolean;
    latest?: { id: number; score: number; max_score: number; passed: boolean } | null;
};

type Props = {
    course: Course;
    progress: { completed: number; total: number };
    quizzes: QuizRow[];
    eligible: boolean;
};

export default function GradesShow({ course, progress, quizzes, eligible }: Props) {
    const percent = progress.total > 0 ? Math.round((progress.completed / progress.total) * 100) : 0;

    return (
        <AppLayout>
            <Button variant="ghost" size="sm" asChild>
                <Link href={`/courses/${course.id}`}>
                    <ArrowLeft /> {course.title}
                </Link>
            </Button>

            <div className="mt-3 flex flex-wrap items-start justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-bold tracking-tight">Nilai Saya</h1>
                    <p className="text-sm text-muted-foreground">Rekap progres dan nilai quiz di course ini.</p>
                </div>
                {eligible && (
                    <Button asChild>
                        <Link href={`/courses/${course.id}/certificate`}>
                            <Award /> Lihat sertifikat
                        </Link>
                    </Button>
                )}
            </div>

            <Card className="mt-6">
                <CardHeader>
                    <CardTitle className="text-base">Progres materi</CardTitle>
                </CardHeader>
                <CardContent>
                    <div className="flex items-center gap-3">
                        <Progress value={percent} className="flex-1" />
                        <span className="text-sm tabular-nums text-muted-foreground">
                            {progress.completed}/{progress.total} · {percent}%
                        </span>
                    </div>
                </CardContent>
            </Card>

            <h2 className="mt-8 font-semibold">Nilai quiz</h2>
            <div className="mt-3 space-y-3">
                {quizzes.length === 0 && <p className="text-sm text-muted-foreground">Belum ada quiz di course ini.</p>}
                {quizzes.map(({ quiz, attempt_count, best_score, passed, latest }) => (
                    <Card key={quiz.id}>
                        <CardContent className="flex flex-wrap items-center justify-between gap-3 pt-6">
                            <div>
                                <p className="font-medium">{quiz.title}</p>
                                <p className="text-xs text-muted-foreground">
                                    {attempt_count}x dikerjakan
                                    {latest && (
                                        <>
                                            {' '}
                                            · terakhir {latest.score}/{latest.max_score}
                                        </>
                                    )}
                                </p>
                            </div>
                            <div className="flex items-center gap-2">
                                {best_score !== null && best_score !== undefined ? (
                                    <Badge variant={passed ? 'secondary' : 'destructive'}>
                                        <BadgeCheck /> Terbaik: {best_score} {passed ? '✓' : ''}
                                    </Badge>
                                ) : (
                                    <Badge variant="outline">Belum dikerjakan</Badge>
                                )}
                                <Button variant="outline" size="sm" asChild>
                                    <Link href={`/courses/${course.id}/quizzes/${quiz.id}`}>
                                        {passed ? 'Lihat' : 'Kerjakan'}
                                    </Link>
                                </Button>
                            </div>
                        </CardContent>
                    </Card>
                ))}
            </div>
        </AppLayout>
    );
}
