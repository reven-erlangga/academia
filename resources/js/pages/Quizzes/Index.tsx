import { Link } from '@inertiajs/react';
import { ArrowLeft, ClipboardList, Trophy } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AppLayout from '@/layouts/AppLayout';
import type { Course, Quiz } from '@/types/lms';

type QuizMeta = { id: number; question_count: number; attempt_count: number };

type Props = {
    course: Course;
    quizzes: Quiz[];
    quiz_meta: QuizMeta[];
};

export default function QuizIndex({ course, quizzes, quiz_meta }: Props) {
    const metaOf = (id: number) => quiz_meta.find((m) => m.id === id);

    return (
        <AppLayout>
            <Button variant="ghost" size="sm" asChild>
                <Link href={`/courses/${course.id}`}>
                    <ArrowLeft /> {course.title}
                </Link>
            </Button>

            <h1 className="mt-3 text-2xl font-bold tracking-tight">Quiz</h1>
            <p className="text-sm text-muted-foreground">
                {quizzes.length} quiz di course ini. Nilai kelulusan minimal mengikuti tiap quiz.
            </p>

            <div className="mt-6 grid gap-4 sm:grid-cols-2">
                {quizzes.map((quiz) => {
                    const meta = metaOf(quiz.id);
                    return (
                        <Card key={quiz.id}>
                            <CardHeader>
                                <div className="flex gap-2">
                                    {meta && meta.attempt_count > 0 ? (
                                        <Badge variant="secondary">
                                            <Trophy /> {meta.attempt_count}x dikerjakan
                                        </Badge>
                                    ) : (
                                        <Badge variant="outline">Belum dikerjakan</Badge>
                                    )}
                                    <Badge variant="outline">Lulus ≥ {quiz.pass_score}</Badge>
                                </div>
                                <CardTitle className="mt-2">{quiz.title}</CardTitle>
                                {quiz.description && <CardDescription>{quiz.description}</CardDescription>}
                            </CardHeader>
                            <CardContent>
                                <p className="text-xs text-muted-foreground">
                                    {meta?.question_count ?? 0} soal
                                    {quiz.time_limit_minutes
                                        ? ` · ${quiz.time_limit_minutes} menit`
                                        : ' · tanpa batas waktu'}
                                </p>
                                <Button className="mt-3" size="sm" asChild>
                                    <Link href={`/courses/${course.id}/quizzes/${quiz.id}`}>
                                        <ClipboardList /> Kerjakan
                                    </Link>
                                </Button>
                            </CardContent>
                        </Card>
                    );
                })}
            </div>
        </AppLayout>
    );
}
