import { Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import AppLayout from '@/layouts/AppLayout';
import type { Course, Quiz } from '@/types/lms';

type Row = {
    attempt: { id: number; score: number; max_score: number; passed: boolean };
    student: { id: number; name: string; email: string };
    pending_essays: number;
};

type Props = {
    course: Course;
    quiz: Quiz;
    rows: Row[];
};

export default function GradingIndex({ course, quiz, rows }: Props) {
    return (
        <AppLayout>
            <Button variant="ghost" size="sm" asChild>
                <Link href={`/courses/${course.id}/quizzes/${quiz.id}`}>
                    <ArrowLeft /> {quiz.title}
                </Link>
            </Button>

            <h1 className="mt-3 text-2xl font-bold tracking-tight">Koreksi: {quiz.title}</h1>
            <p className="text-sm text-muted-foreground">
                {rows.length} percobaan masuk. Essay dikoreksi manual, PG sudah otomatis.
            </p>

            <div className="mt-6 space-y-3">
                {rows.length === 0 && (
                    <Card className="border-dashed">
                        <CardContent className="p-8 text-center text-sm text-muted-foreground">
                            Belum ada yang mengerjakan quiz ini.
                        </CardContent>
                    </Card>
                )}
                {rows.map(({ attempt, student, pending_essays }) => (
                    <Card key={attempt.id}>
                        <CardContent className="flex flex-wrap items-center justify-between gap-3 pt-6">
                            <div>
                                <p className="font-medium">{student.name}</p>
                                <p className="text-xs text-muted-foreground">
                                    {student.email} · {attempt.score}/{attempt.max_score}
                                </p>
                            </div>
                            <div className="flex items-center gap-2">
                                {pending_essays > 0 ? (
                                    <Badge variant="destructive">{pending_essays} essay perlu dikoreksi</Badge>
                                ) : (
                                    <Badge variant={attempt.passed ? 'secondary' : 'outline'}>
                                        {attempt.passed ? 'Lulus ✓' : 'Dinilai'}
                                    </Badge>
                                )}
                                <Button variant="outline" size="sm" asChild>
                                    <Link href={`/courses/${course.id}/quizzes/${quiz.id}/grading/${attempt.id}`}>
                                        Koreksi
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
