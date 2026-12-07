import { Link } from '@inertiajs/react';
import { ArrowLeft, CheckCircle2, RotateCcw, XCircle } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Progress } from '@/components/ui/progress';
import AppLayout from '@/layouts/AppLayout';
import type { AttemptDetail, Course, Quiz, QuizAttempt } from '@/types/lms';

type DetailWithFeedback = AttemptDetail & { feedback?: string | null };

type Props = {
    course: Course;
    quiz: Quiz;
    attempt: QuizAttempt;
    detail: DetailWithFeedback[];
};

export default function AttemptShow({ course, quiz, attempt, detail }: Props) {
    const percent = attempt.max_score > 0 ? Math.round((attempt.score / attempt.max_score) * 100) : 0;

    return (
        <AppLayout>
            <Button variant="ghost" size="sm" asChild>
                <Link href={`/courses/${course.id}/quizzes/${quiz.id}`}>
                    <ArrowLeft /> Kembali ke quiz
                </Link>
            </Button>

            <Card className="mt-4">
                <CardHeader>
                    <div className="flex flex-wrap items-center gap-2">
                        <CardTitle>Hasil: {quiz.title}</CardTitle>
                        {attempt.passed ? (
                            <Badge variant="secondary">Lulus ✓</Badge>
                        ) : (
                            <Badge variant="destructive">Belum lulus</Badge>
                        )}
                    </div>
                </CardHeader>
                <CardContent>
                    <div className="flex items-center gap-4">
                        <span className="text-3xl font-bold tabular-nums">
                            {attempt.score}
                            <span className="text-lg text-muted-foreground">/{attempt.max_score}</span>
                        </span>
                        <div className="flex-1">
                            <Progress value={percent} />
                            <p className="mt-1 text-xs text-muted-foreground">
                                {percent}% · lulus minimal {quiz.pass_score}
                            </p>
                        </div>
                        <Button variant="outline" asChild>
                            <Link href={`/courses/${course.id}/quizzes/${quiz.id}`}>
                                <RotateCcw /> Coba lagi
                            </Link>
                        </Button>
                    </div>
                </CardContent>
            </Card>

            <div className="mt-6 space-y-4">
                {detail.map((d, i) => (
                    <Card key={d.id}>
                        <CardHeader>
                            <CardTitle className="flex items-start gap-2 text-base">
                                {d.is_correct ? (
                                    <CheckCircle2 className="mt-0.5 size-5 shrink-0 text-emerald-600" />
                                ) : (
                                    <XCircle className="mt-0.5 size-5 shrink-0 text-red-500" />
                                )}
                                <span>
                                    {i + 1}. {d.question}
                                </span>
                            </CardTitle>
                        </CardHeader>
                        <CardContent className="space-y-1 text-sm">
                            <p>
                                <span className="text-muted-foreground">Jawabanmu: </span>
                                <span className="font-medium">{d.given || '— (kosong)'}</span>
                            </p>
                            {!d.is_correct && d.correct_answer && (
                                <p>
                                    <span className="text-muted-foreground">Kunci: </span>
                                    <span className="font-medium text-emerald-700">{d.correct_answer}</span>
                                </p>
                            )}
                            {d.question_type === 'essay' && !d.feedback && (
                                <p className="text-xs text-muted-foreground">
                                    Essay dinilai manual oleh guru — nilai bisa bertambah setelah dikoreksi.
                                </p>
                            )}
                            {d.feedback && (
                                <div className="rounded-lg bg-accent px-3 py-2">
                                    <p className="text-xs font-medium">Masukan guru:</p>
                                    <p className="whitespace-pre-wrap">{d.feedback}</p>
                                </div>
                            )}
                            <p className="text-xs text-muted-foreground">
                                +{d.points_earned}/{d.points} poin
                            </p>
                        </CardContent>
                    </Card>
                ))}
            </div>
        </AppLayout>
    );
}
