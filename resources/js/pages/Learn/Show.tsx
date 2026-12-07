import { Form, Link, router, usePage } from '@inertiajs/react';
import { ArrowLeft, Download, MessageCircle, Trash2, Upload } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Progress } from '@/components/ui/progress';
import AppLayout from '@/layouts/AppLayout';
import type { Attachment, Course, Lesson, LessonComment, Module } from '@/types/lms';

type Props = {
    course: Course;
    module: Module;
    lesson: Lesson;
    modules: Module[];
    prev_id?: number | null;
    next_id?: number | null;
    is_completed: boolean;
    progress: number;
    attachments: Attachment[];
    comments: LessonComment[];
    is_staff: boolean;
};

function toEmbedUrl(url: string): string | null {
    try {
        const u = new URL(url);
        if (u.hostname.includes('youtube.com') && u.searchParams.get('v')) {
            return `https://www.youtube.com/embed/${u.searchParams.get('v')}`;
        }
        if (u.hostname.includes('youtu.be')) {
            return `https://www.youtube.com/embed/${u.pathname.slice(1)}`;
        }
        return null;
    } catch {
        return null;
    }
}

function isDirectVideo(url: string) {
    return /\.(mp4|webm|ogg)(\?|$)/i.test(url);
}

function formatBytes(bytes?: number | null) {
    if (!bytes) return '';
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

export default function LearnShow({
    course,
    module,
    lesson,
    modules,
    prev_id,
    next_id,
    is_completed,
    progress,
    attachments,
    comments,
    is_staff,
}: Props) {
    const { auth } = usePage<{ auth: { user?: { id: number } | null } }>().props;
    const myId = auth?.user?.id;
    const embed = lesson.video_url ? toEmbedUrl(lesson.video_url) : null;
    const directVideo = lesson.video_url && isDirectVideo(lesson.video_url) ? lesson.video_url : null;

    return (
        <AppLayout>
            <div className="flex items-center justify-between gap-4">
                <Button variant="ghost" size="sm" asChild>
                    <Link href={`/courses/${course.id}`}>
                        <ArrowLeft /> {course.title}
                    </Link>
                </Button>
                <div className="flex items-center gap-2">
                    <Progress value={progress} className="w-32" />
                    <span className="text-sm text-muted-foreground tabular-nums">{progress}%</span>
                </div>
            </div>

            <div className="mt-4 grid gap-6 lg:grid-cols-[1fr_300px]">
                <div className="space-y-6">
                    <Card>
                        <CardHeader>
                            <p className="text-xs tracking-wide text-muted-foreground uppercase">{module.title}</p>
                            <CardTitle className="text-2xl">{lesson.title}</CardTitle>
                        </CardHeader>
                        <CardContent>
                            {directVideo && (
                                <video controls src={directVideo} className="aspect-video w-full rounded-lg bg-black" />
                            )}
                            {!directVideo && embed && (
                                <div className="aspect-video overflow-hidden rounded-lg bg-black">
                                    <iframe src={embed} title={lesson.title} className="size-full" allowFullScreen />
                                </div>
                            )}
                            {lesson.body ? (
                                <div className="mt-4 text-[15px] leading-relaxed whitespace-pre-wrap">
                                    {lesson.body}
                                </div>
                            ) : (
                                !directVideo &&
                                !embed && <p className="mt-2 text-sm text-muted-foreground">Materi belum diisi.</p>
                            )}
                            {lesson.video_url && !directVideo && !embed && (
                                <Button variant="outline" className="mt-4" asChild>
                                    <a href={lesson.video_url} target="_blank" rel="noreferrer">
                                        Buka video eksternal
                                    </a>
                                </Button>
                            )}

                            <div className="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-border pt-5">
                                <div>
                                    {prev_id && (
                                        <Button variant="outline" asChild>
                                            <Link href={`/courses/${course.id}/lessons/${prev_id}`}>← Sebelumnya</Link>
                                        </Button>
                                    )}
                                </div>
                                <div className="flex items-center gap-3">
                                    {is_completed ? (
                                        <>
                                            <Badge variant="secondary">Selesai ✓</Badge>
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                onClick={() => router.delete(`/lessons/${lesson.id}/complete`)}
                                            >
                                                Batalkan
                                            </Button>
                                        </>
                                    ) : (
                                        <Button onClick={() => router.post(`/lessons/${lesson.id}/complete`)}>
                                            Tandai selesai
                                        </Button>
                                    )}
                                    {next_id && (
                                        <Button variant="secondary" asChild>
                                            <Link href={`/courses/${course.id}/lessons/${next_id}`}>Lanjut →</Link>
                                        </Button>
                                    )}
                                </div>
                            </div>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle className="text-base">
                                Materi unduhan {attachments.length > 0 && `(${attachments.length})`}
                            </CardTitle>
                        </CardHeader>
                        <CardContent>
                            {attachments.length === 0 ? (
                                <p className="text-sm text-muted-foreground">
                                    Belum ada file lampiran untuk lesson ini.
                                </p>
                            ) : (
                                <ul className="divide-y divide-border">
                                    {attachments.map((a) => (
                                        <li key={a.id} className="flex items-center justify-between gap-3 py-2.5">
                                            <div className="min-w-0">
                                                <p className="truncate text-sm font-medium">{a.title}</p>
                                                <p className="text-xs text-muted-foreground">
                                                    {a.original_name}
                                                    {a.size_bytes ? ` · ${formatBytes(a.size_bytes)}` : ''}
                                                </p>
                                            </div>
                                            <div className="flex shrink-0 gap-2">
                                                <Button size="sm" variant="outline" asChild>
                                                    <a href={`/attachments/${a.id}/download`}>
                                                        <Download /> Unduh
                                                    </a>
                                                </Button>
                                                {is_staff && (
                                                    <Button
                                                        size="sm"
                                                        variant="ghost"
                                                        onClick={() => router.delete(`/attachments/${a.id}`)}
                                                    >
                                                        <Trash2 />
                                                    </Button>
                                                )}
                                            </div>
                                        </li>
                                    ))}
                                </ul>
                            )}

                            {is_staff && (
                                <Form
                                    action={`/lessons/${lesson.id}/attachments`}
                                    method="post"
                                    className="mt-4 space-y-3 rounded-lg border border-dashed border-border p-4"
                                >
                                    {({ errors, processing }) => (
                                        <>
                                            <p className="text-sm font-medium">
                                                <Upload className="mr-1 inline size-4" />
                                                Upload materi (khusus guru/admin)
                                            </p>
                                            <div className="grid gap-3 sm:grid-cols-2">
                                                <div className="space-y-1.5">
                                                    <Label htmlFor="att-title">Judul</Label>
                                                    <Input
                                                        id="att-title"
                                                        name="title"
                                                        required
                                                        maxLength={120}
                                                        placeholder="Slide pertemuan 1"
                                                    />
                                                    {errors.title && (
                                                        <p className="text-xs text-red-600">{errors.title}</p>
                                                    )}
                                                </div>
                                                <div className="space-y-1.5">
                                                    <Label htmlFor="att-file">File (maks 15 MB)</Label>
                                                    <Input id="att-file" name="file" type="file" required />
                                                    {errors.file && (
                                                        <p className="text-xs text-red-600">{errors.file}</p>
                                                    )}
                                                </div>
                                            </div>
                                            <Button type="submit" size="sm" disabled={processing}>
                                                {processing ? 'Mengunggah...' : 'Upload'}
                                            </Button>
                                        </>
                                    )}
                                </Form>
                            )}
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle className="text-base">
                                <MessageCircle className="mr-1 inline size-4" />
                                Diskusi {comments.length > 0 && `(${comments.length})`}
                            </CardTitle>
                        </CardHeader>
                        <CardContent>
                            {comments.length === 0 ? (
                                <p className="text-sm text-muted-foreground">
                                    Belum ada diskusi. Jadilah yang pertama bertanya!
                                </p>
                            ) : (
                                <ul className="space-y-3">
                                    {comments.map((c) => (
                                        <li key={c.id} className="rounded-lg border border-border px-4 py-3">
                                            <div className="flex items-center justify-between gap-2">
                                                <p className="text-sm font-medium">
                                                    {c.user.name}
                                                    {c.user.role !== 'pelajar' && (
                                                        <span className="ml-2 rounded-full bg-secondary px-2 py-0.5 text-[11px] text-secondary-foreground">
                                                            {c.user.role}
                                                        </span>
                                                    )}
                                                </p>
                                                {(myId === c.user_id || is_staff) && (
                                                    <Button
                                                        variant="ghost"
                                                        size="sm"
                                                        onClick={() => router.delete(`/comments/${c.id}`)}
                                                    >
                                                        <Trash2 />
                                                    </Button>
                                                )}
                                            </div>
                                            <p className="mt-1 text-sm whitespace-pre-wrap">{c.body}</p>
                                        </li>
                                    ))}
                                </ul>
                            )}

                            <Form action={`/lessons/${lesson.id}/comments`} method="post" className="mt-4 space-y-3">
                                {({ errors, processing }) => (
                                    <>
                                        <div className="space-y-1.5">
                                            <Label htmlFor="comment-body">Tulis komentar</Label>
                                            <textarea
                                                id="comment-body"
                                                name="body"
                                                rows={3}
                                                required
                                                maxLength={2000}
                                                placeholder="Tanya atau berbagi pemahamanmu di sini..."
                                                className="w-full rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-xs outline-none placeholder:text-muted-foreground focus-visible:ring-2 focus-visible:ring-ring/50"
                                            />
                                            {errors.body && <p className="text-xs text-red-600">{errors.body}</p>}
                                        </div>
                                        <Button type="submit" size="sm" disabled={processing}>
                                            {processing ? 'Mengirim...' : 'Kirim'}
                                        </Button>
                                    </>
                                )}
                            </Form>
                        </CardContent>
                    </Card>
                </div>

                <Card className="h-fit">
                    <CardHeader className="pb-3">
                        <CardTitle className="text-sm">Daftar materi</CardTitle>
                    </CardHeader>
                    <CardContent className="max-h-[70vh] overflow-auto p-0">
                        {modules.map((m) => (
                            <div key={m.id}>
                                <p className="bg-muted px-4 py-2 text-xs font-medium tracking-wide text-muted-foreground uppercase">
                                    {m.title}
                                </p>
                                {m.lessons.map((l) => (
                                    <Link
                                        key={l.id}
                                        href={`/courses/${course.id}/lessons/${l.id}`}
                                        className={`block border-l-2 px-4 py-2.5 text-sm hover:bg-accent ${
                                            l.id === lesson.id
                                                ? 'border-primary bg-accent font-medium'
                                                : 'border-transparent'
                                        }`}
                                    >
                                        {l.title}
                                    </Link>
                                ))}
                            </div>
                        ))}
                    </CardContent>
                </Card>
            </div>
        </AppLayout>
    );
}
