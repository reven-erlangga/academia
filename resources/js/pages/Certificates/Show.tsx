import { Award } from 'lucide-react';

import { Button } from '@/components/ui/button';
import AppLayout from '@/layouts/AppLayout';
import type { Course } from '@/types/lms';

type Props = {
    course: Course;
    student: { name: string; email: string };
    completed_lessons: number;
    quizzes_passed: number;
    issued_at: string;
};

export default function CertificateShow({ course, student, completed_lessons, quizzes_passed, issued_at }: Props) {
    const date = new Date(issued_at).toLocaleDateString('id-ID', {
        day: 'numeric',
        month: 'long',
        year: 'numeric',
    });

    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl">
                <div className="mb-4 flex justify-end gap-2 print:hidden">
                    <Button onClick={() => window.print()}>Cetak / Simpan PDF</Button>
                </div>
                <div className="rounded-2xl border-4 border-double border-zinc-900 bg-white p-10 text-center">
                    <Award className="mx-auto size-12" />
                    <p className="mt-4 text-xs tracking-[0.3em] text-zinc-500 uppercase">Sertifikat Penyelesaian</p>
                    <h1 className="mt-2 text-3xl font-bold tracking-tight">{course.title}</h1>
                    <p className="mt-6 text-sm text-zinc-500">Diberikan kepada</p>
                    <p className="mt-1 text-2xl font-semibold">{student.name}</p>
                    <p className="mt-1 text-sm text-zinc-500">{student.email}</p>
                    <div className="mx-auto mt-6 flex max-w-md items-center justify-center gap-8 text-sm">
                        <div>
                            <p className="text-2xl font-bold">{completed_lessons}</p>
                            <p className="text-zinc-500">materi selesai</p>
                        </div>
                        <div className="h-10 w-px bg-zinc-200" />
                        <div>
                            <p className="text-2xl font-bold">{quizzes_passed}</p>
                            <p className="text-zinc-500">quiz lulus</p>
                        </div>
                    </div>
                    <p className="mt-8 text-xs text-zinc-500">Academia · diterbitkan {date}</p>
                </div>
            </div>
        </AppLayout>
    );
}
