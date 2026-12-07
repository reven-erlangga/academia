import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft, ClipboardCheck, Send, Timer } from 'lucide-react';
import { useEffect, useState } from 'react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/AppLayout';
import type { Course, PublicQuestion, Quiz, QuizAttempt } from '@/types/lms';

type Props = {
    course: Course;
    quiz: Quiz;
    questions: PublicQuestion[];
    attempts: QuizAttempt[];
    best_score?: number | null;
    is_staff: boolean;
};

function formatTime(totalSeconds: number) {
    const m = Math.floor(totalSeconds / 60);
    const s = totalSeconds % 60;
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

export default function QuizShow({ course, quiz, questions, attempts, best_score, is_staff }: Props) {
    const { data, setData, post, processing, errors } = useForm<{ answers: { question_id: number; answer: string }[] }>(
        {
            answers: questions.map((q) => ({ question_id: q.id, answer: '' })),
        },
    );
    const [secondsLeft, setSecondsLeft] = useState<number | null>(
        quiz.time_limit_minutes ? quiz.time_limit_minutes * 60 : null,
    );

    useEffect(() => {
        if (secondsLeft === null) return;
        if (secondsLeft <= 0) {
            post(`/courses/${course.id}/quizzes/${quiz.id}/attempts`);
            return;
        }
        const t = setTimeout(() => setSecondsLeft((s) => (s === null ? s : s - 1)), 1000);
        return () => clearTimeout(t);
    }, [secondsLeft, post, course.id, quiz.id]);

    const setAnswer = (question_id: number, answer: string) => {
        setData(
            'answers',
            data.answers.map((a) => (a.question_id === question_id ? { ...a, answer } : a)),
        );
    };

    return (
        <AppLayout>
            <Button variant="ghost" size="sm" asChild>
                <Link href={`/courses/${course.id}/quizzes`}>
                    <ArrowLeft /> Semua quiz
                </Link>
            </Button>

            <div className="mt-3 flex flex-wrap items-start justify-between gap-3">
                <div>
                    <h1 className="text-2xl font-bold tracking-tight">{quiz.title}</h1>
                    {quiz.description && <p className="mt-1 text-sm text-muted-foreground">{quiz.description}</p>}
                    <div className="mt-2 flex gap-2">
                        <Badge variant="outline">{questions.length} soal</Badge>
                        <Badge variant="outline">Lulus ≥ {quiz.pass_score}</Badge>
                        {best_score !== null && best_score !== undefined && (
                            <Badge variant="secondary">Skor terbaik: {best_score}</Badge>
                        )}
                    </div>
                </div>
                {secondsLeft !== null && (
                    <Badge variant={secondsLeft < 60 ? 'destructive' : 'default'}>
                        <Timer /> {formatTime(secondsLeft)}
                    </Badge>
                )}
                {is_staff && (
                    <Button variant="outline" asChild>
                        <Link href={`/courses/${course.id}/quizzes/${quiz.id}/grading`}>
                            <ClipboardCheck /> Koreksi
                        </Link>
                    </Button>
                )}
            </div>

            {attempts.length > 0 && (
                <div className="mt-4 flex flex-wrap gap-2 text-sm">
                    <span className="text-muted-foreground">Riwayat:</span>
                    {attempts.map((a) => (
                        <Link
                            key={a.id}
                            href={`/quiz-attempts/${a.id}`}
                            className="font-medium underline underline-offset-4"
                        >
                            #{a.id} · {a.score}/{a.max_score} {a.passed ? '✓' : ''}
                        </Link>
                    ))}
                </div>
            )}

            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    post(`/courses/${course.id}/quizzes/${quiz.id}/attempts`);
                }}
                className="mt-6 space-y-4"
            >
                {questions.map((q, i) => (
                    <Card key={q.id}>
                        <CardHeader>
                            <CardTitle className="text-base">
                                {i + 1}. {q.question}
                                <span className="ml-2 text-xs font-normal text-muted-foreground">
                                    ({q.points} poin)
                                </span>
                            </CardTitle>
                        </CardHeader>
                        <CardContent>
                            {(q.question_type === 'multiple_choice' || q.question_type === 'true_false') &&
                            q.options ? (
                                <div className="space-y-2">
                                    {q.options.map((opt) => (
                                        <label
                                            key={opt}
                                            className="flex cursor-pointer items-center gap-3 rounded-lg border border-border px-4 py-2.5 text-sm transition-colors has-checked:border-primary has-checked:bg-accent"
                                        >
                                            <input
                                                type="radio"
                                                name={`q-${q.id}`}
                                                value={opt}
                                                checked={
                                                    data.answers.find((a) => a.question_id === q.id)?.answer === opt
                                                }
                                                onChange={() => setAnswer(q.id, opt)}
                                                className="size-4 accent-zinc-900"
                                            />
                                            {opt}
                                        </label>
                                    ))}
                                </div>
                            ) : (
                                <div className="space-y-2">
                                    <Label htmlFor={`q-${q.id}`}>Jawabanmu</Label>
                                    <textarea
                                        id={`q-${q.id}`}
                                        rows={4}
                                        value={data.answers.find((a) => a.question_id === q.id)?.answer ?? ''}
                                        onChange={(e) => setAnswer(q.id, e.target.value)}
                                        placeholder="Tulis jawabanmu di sini..."
                                        className="w-full rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-xs outline-none placeholder:text-muted-foreground focus-visible:ring-2 focus-visible:ring-ring/50"
                                    />
                                    <p className="text-xs text-muted-foreground">
                                        Soal essay dinilai manual oleh guru.
                                    </p>
                                </div>
                            )}
                        </CardContent>
                    </Card>
                ))}

                {errors.answers && <p className="text-sm text-red-600">{errors.answers}</p>}

                <Button type="submit" disabled={processing} size="lg">
                    <Send /> {processing ? 'Mengirim...' : 'Kumpulkan jawaban'}
                </Button>
            </form>
        </AppLayout>
    );
}
