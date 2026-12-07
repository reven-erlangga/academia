import { Form, Link } from '@inertiajs/react';
import { Search } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import AppLayout from '@/layouts/AppLayout';
import type { Course, Paginator } from '@/types/lms';

type Props = {
    courses: Paginator<Course>;
    filters: { q?: string | null; category?: string | null; level?: string | null };
};

export default function CourseIndex({ courses, filters }: Props) {
    return (
        <AppLayout>
            <div className="mb-6 flex flex-wrap items-end justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-bold tracking-tight">Katalog Course</h1>
                    <p className="text-sm text-muted-foreground">{courses.total} course tersedia untuk dipelajari.</p>
                </div>
                <Form action="/courses" method="get" options={{ preserveState: true }}>
                    {({ processing }) => (
                        <div className="flex gap-2">
                            <div className="relative">
                                <Search className="absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
                                <Input
                                    name="q"
                                    defaultValue={filters.q ?? ''}
                                    placeholder="Cari course..."
                                    className="pl-9"
                                />
                            </div>
                            <Button type="submit" disabled={processing}>
                                Cari
                            </Button>
                        </div>
                    )}
                </Form>
            </div>

            {courses.data.length === 0 ? (
                <Card className="border-dashed">
                    <CardContent className="p-12 text-center">
                        <p className="font-medium">Belum ada course.</p>
                        <p className="mt-1 text-sm text-muted-foreground">Coba kata kunci atau filter lain.</p>
                    </CardContent>
                </Card>
            ) : (
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                    {courses.data.map((course) => (
                        <Link key={course.id} href={`/courses/${course.id}`}>
                            <Card className="h-full transition-colors hover:border-primary">
                                <CardHeader>
                                    <div className="flex gap-2">
                                        <Badge variant="secondary">{course.category}</Badge>
                                        <Badge variant="outline">{course.level}</Badge>
                                    </div>
                                    <CardTitle className="mt-2 text-lg">{course.title}</CardTitle>
                                    {course.description && (
                                        <CardDescription className="line-clamp-2">{course.description}</CardDescription>
                                    )}
                                </CardHeader>
                                <CardContent>
                                    <span className="text-sm font-medium text-primary underline underline-offset-4">
                                        Lihat silabus
                                    </span>
                                </CardContent>
                            </Card>
                        </Link>
                    ))}
                </div>
            )}

            <nav className="mt-8 flex flex-wrap gap-1">
                {courses.links.map((link, i) =>
                    link.url ? (
                        <Button key={i} variant={link.active ? 'default' : 'outline'} size="sm" asChild>
                            <Link href={link.url} preserveState>
                                <span dangerouslySetInnerHTML={{ __html: link.label }} />
                            </Link>
                        </Button>
                    ) : (
                        <Button key={i} variant="ghost" size="sm" disabled>
                            <span dangerouslySetInnerHTML={{ __html: link.label }} />
                        </Button>
                    ),
                )}
            </nav>
        </AppLayout>
    );
}
