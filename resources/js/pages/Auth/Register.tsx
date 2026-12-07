import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/AppLayout';

export default function Register() {
    return (
        <AppLayout>
            <Card className="mx-auto max-w-md">
                <CardHeader>
                    <CardTitle className="text-xl">Daftar</CardTitle>
                    <CardDescription>Buat akun pelajar barumu.</CardDescription>
                </CardHeader>
                <CardContent>
                    <Form action="/register" method="post">
                        {({ errors, processing }) => (
                            <div className="space-y-4">
                                <div className="space-y-1.5">
                                    <Label htmlFor="name">Nama</Label>
                                    <Input id="name" name="name" required maxLength={255} />
                                    {errors.name && <p className="text-xs text-red-600">{errors.name}</p>}
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="email">Email</Label>
                                    <Input id="email" name="email" type="email" required />
                                    {errors.email && <p className="text-xs text-red-600">{errors.email}</p>}
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="password">Password</Label>
                                    <Input id="password" name="password" type="password" required />
                                    {errors.password && <p className="text-xs text-red-600">{errors.password}</p>}
                                </div>
                                <div className="space-y-1.5">
                                    <Label htmlFor="password_confirmation">Konfirmasi password</Label>
                                    <Input
                                        id="password_confirmation"
                                        name="password_confirmation"
                                        type="password"
                                        required
                                    />
                                </div>
                                <Button type="submit" disabled={processing} className="w-full">
                                    {processing ? 'Memproses...' : 'Daftar'}
                                </Button>
                            </div>
                        )}
                    </Form>
                    <p className="mt-4 text-center text-sm text-muted-foreground">
                        Sudah punya akun?{' '}
                        <Link href="/login" className="font-medium underline underline-offset-4">
                            Masuk
                        </Link>
                    </p>
                </CardContent>
            </Card>
        </AppLayout>
    );
}
