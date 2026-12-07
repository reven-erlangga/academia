import { Link, useForm } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/AppLayout';
import type { AttemptDetail, Course, Quiz, QuizAttempt } from '@/types/lms';

type GradeDetail = AttemptDetail & { feedback?: string | null };

type Props = {
    course: Course;
    quiz: Quiz;
    attempt: QuizAttempt;
    student: { id: number; name: string; email: string };
    detail: GradeDetail[];
};

export default function GradingShow({ course, quiz, attempt, student, detail }: Props) {
    const essays = detail.filter((d) => d.question_type === 'essay');
    const { data, setData, post, processing } = useForm({
        grades: essays.map((d) => ({
            question_id: d.id,
            points: d.points_earned,
            feedback: d.feedback ?? '',
        })),
    });

    const setGrade = (question_id: number, patch: Partial<{ points: number; feedback: string }>) => {
        setData(
            'grades',
            data.grades.map((g) => (g.question_id === question_id ? { ...g, ...patch } : g)),
        );
    };

    return (
        <AppLayout>
            <Button variant="ghost" size="sm" asChild>
                <Link href={`/courses/${course.id}/quizzes/${quiz.id}/grading`}>
                    <ArrowLeft /> Semua percobaan
                </Link>
            </Button>

            <h1 className="mt-3 text-2xl font-bold tracking-tight">Koreksi essay</h1>
            <p className="text-sm text-muted-foreground">
                {student.name} ({student.email}) · skor sementara {attempt.score}/{attempt.max_score}
            </p>

            <form
                onSubmit={(e) => {
                    e.preventDefault();
                    post(`/courses/${course.id}/quizzes/${quiz.id}/grading/${attempt.id}`);
                }}
                className="mt-6 space-y-4"
            >
                {essays.length === 0 && (
                    <Card className="border-dashed">
                        <CardContent className="p-8 text-center text-sm text-muted-foreground">
                            Tidak ada soal essay di percobaan ini — semua sudah dinilai otomatis.
                        </CardContent>
                    </Card>
                )}
                {essays.map((d, i) => (
                    <Card key={d.id}>
                        <CardHeader>
                            <CardTitle className="text-base">
                                {i + 1}. {d.question}
                                <span className="ml-2 text-xs font-normal text-muted-foreground">
                                    (maks {d.points} poin)
                                </span>
                            </CardTitle>
                        </CardHeader>
                        <CardContent className="space-y-4">
                            <div className="rounded-lg bg-muted px-4 py-3 text-sm whitespace-pre-wrap">
                                {d.given || '(kosong)'}
                            </div>
                            <div className="grid gap-4 sm:grid-cols-[140px_1fr]">
                                <div className="space-y-1.5">
                                    <Label htmlFor={`points-${d.id}`}>Nilai</Label>
                                    <Input
                                        id={`points-${d.id}`}
                                        type="number"
                                        min={0}
                                        max={d.points}
                                        value={data.grades.find((g) => g.question_id === d.id)?.points ?? 0}
                                        onChange={(e) =>
                                            setGrade(d.id, {
                                                points: Number(e.target.value),
                                            })
                                        }
                                    />
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor={`feedback-${d.id}`}>Masukan untuk pelajar (opsional)</Label>
                                    <textarea
                                        id={`feedback-${d.id}`}
                                        rows={3}
                                        value={data.grades.find((g) => g.question_id === d.id)?.feedback ?? ''}
                                        onChange={(e) => setGrade(d.id, { feedback: e.target.value })}
                                        placeholder="Contoh: logikanya benar, tapi kurang penanganan kasus kosong."
                                        className="w-full rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-xs outline-none placeholder:text-muted-foreground focus-visible:ring-2 focus-visible:ring-ring/50"
                                    />
                                </div>
                            </div>
                        </CardContent>
                    </Card>
                ))}

                {essays.length > 0 && (
                    <Button type="submit" disabled={processing} size="lg">
                        {processing ? 'Menyimpan...' : 'Simpan koreksi'}
                    </Button>
                )}
            </form>

            <h2 className="mt-10 font-semibold">Soal otomatis (tidak bisa diubah di sini)</h2>
            <div className="mt-3 space-y-3">
                {detail
                    .filter((d) => d.question_type !== 'essay')
                    .map((d) => (
                        <Card key={d.id}>
                            <CardContent className="pt-6 text-sm">
                                <p className="font-medium">{d.question}</p>
                                <p className="mt-1 text-muted-foreground">
                                    Jawaban: {d.given || '—'} · +{d.points_earned}/{d.points}
                                </p>
                            </CardContent>
                        </Card>
                    ))}
            </div>
        </AppLayout>
    );
}
