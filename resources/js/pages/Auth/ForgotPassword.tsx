import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/AppLayout';

export default function ForgotPassword() {
    return (
        <AppLayout>
            <Card className="mx-auto max-w-md">
                <CardHeader>
                    <CardTitle className="text-xl">Lupa password</CardTitle>
                    <CardDescription>Masukkan email akunmu, kami kirim link reset.</CardDescription>
                </CardHeader>
                <CardContent>
                    <Form action="/forgot-password" method="post">
                        {({ errors, processing }) => (
                            <div className="space-y-4">
                                <div className="space-y-1.5">
                                    <Label htmlFor="email">Email</Label>
                                    <Input id="email" name="email" type="email" required />
                                    {errors.email && <p className="text-xs text-red-600">{errors.email}</p>}
                                </div>
                                <Button type="submit" disabled={processing} className="w-full">
                                    {processing ? 'Mengirim...' : 'Kirim link reset'}
                                </Button>
                            </div>
                        )}
                    </Form>
                    <p className="mt-4 text-center text-sm text-muted-foreground">
                        <Link href="/login" className="font-medium underline underline-offset-4">
                            Kembali masuk
                        </Link>
                    </p>
                </CardContent>
            </Card>
        </AppLayout>
    );
}
