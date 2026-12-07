import { Form, Link } from '@inertiajs/react';
import { LogIn } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/AppLayout';

export default function Login() {
    return (
        <AppLayout>
            <Card className="mx-auto max-w-md">
                <CardHeader>
                    <CardTitle className="text-xl">Masuk</CardTitle>
                    <CardDescription>Masuk untuk melanjutkan belajarmu.</CardDescription>
                </CardHeader>
                <CardContent>
                    <Form action="/login" method="post">
                        {({ errors, processing }) => (
                            <div className="space-y-4">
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
                                <label className="flex items-center gap-2 text-sm text-muted-foreground">
                                    <input type="checkbox" name="remember" value="1" />
                                    Ingat saya
                                </label>
                                <Button type="submit" disabled={processing} className="w-full">
                                    <LogIn /> {processing ? 'Memproses...' : 'Masuk'}
                                </Button>
                            </div>
                        )}
                    </Form>
                    <p className="mt-4 text-center text-sm text-muted-foreground">
                        Belum punya akun?{' '}
                        <Link href="/register" className="font-medium underline underline-offset-4">
                            Daftar
                        </Link>
                    </p>
                    <p className="mt-1 text-center text-sm text-muted-foreground">
                        <Link href="/forgot-password" className="font-medium underline underline-offset-4">
                            Lupa password?
                        </Link>
                    </p>
                    <p className="mt-2 text-center text-xs text-muted-foreground">
                        Demo: pelajar@academia.test / guru@academia.test / admin@academia.test · password: password
                    </p>
                </CardContent>
            </Card>
        </AppLayout>
    );
}
