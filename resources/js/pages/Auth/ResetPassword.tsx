import { Form, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/AppLayout';

type Props = {
    token: string;
    email: string;
    valid: boolean;
};

export default function ResetPassword({ token, email, valid }: Props) {
    return (
        <AppLayout>
            <Card className="mx-auto max-w-md">
                <CardHeader>
                    <CardTitle className="text-xl">Buat password baru</CardTitle>
                    <CardDescription>
                        {valid
                            ? 'Link valid. Silakan isi password barumu.'
                            : 'Link ini kedaluwarsa atau sudah dipakai. Minta link baru.'}
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    {valid ? (
                        <Form action="/reset-password" method="post">
                            {({ errors, processing }) => (
                                <div className="space-y-4">
                                    <input type="hidden" name="token" value={token} />
                                    <div className="space-y-1.5">
                                        <Label htmlFor="email">Email</Label>
                                        <Input
                                            id="email"
                                            name="email"
                                            type="email"
                                            defaultValue={email}
                                            required
                                            readOnly
                                        />
                                        {errors.email && <p className="text-xs text-red-600">{errors.email}</p>}
                                    </div>
                                    <div className="space-y-1.5">
                                        <Label htmlFor="password">Password baru</Label>
                                        <Input id="password" name="password" type="password" required />
                                        {errors.password && <p className="text-xs text-red-600">{errors.password}</p>}
                                    </div>
                                    <div className="space-y-1.5">
                                        <Label htmlFor="password_confirmation">Konfirmasi password baru</Label>
                                        <Input
                                            id="password_confirmation"
                                            name="password_confirmation"
                                            type="password"
                                            required
                                        />
                                    </div>
                                    <Button type="submit" disabled={processing} className="w-full">
                                        {processing ? 'Menyimpan...' : 'Simpan password baru'}
                                    </Button>
                                </div>
                            )}
                        </Form>
                    ) : (
                        <Button asChild className="w-full">
                            <Link href="/forgot-password">Minta link baru</Link>
                        </Button>
                    )}
                </CardContent>
            </Card>
        </AppLayout>
    );
}
