import { Form } from '@inertiajs/react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/AppLayout';

type Props = {
    user: { id: number; name: string; email: string; role: string };
};

export default function ProfileShow({ user }: Props) {
    return (
        <AppLayout>
            <h1 className="text-2xl font-bold tracking-tight">Profil</h1>
            <p className="text-sm text-muted-foreground">Kelola akun belajarmu.</p>

            <div className="mt-6 grid gap-4 lg:grid-cols-2">
                <Card>
                    <CardHeader>
                        <CardTitle className="text-base">Data diri</CardTitle>
                        <CardDescription>
                            {user.email} · <Badge variant="outline">{user.role}</Badge>
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Form action="/profile" method="put">
                            {({ errors, processing }) => (
                                <div className="space-y-4">
                                    <div className="space-y-1.5">
                                        <Label htmlFor="name">Nama</Label>
                                        <Input
                                            id="name"
                                            name="name"
                                            defaultValue={user.name}
                                            required
                                            maxLength={255}
                                        />
                                        {errors.name && <p className="text-xs text-red-600">{errors.name}</p>}
                                    </div>
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Menyimpan...' : 'Simpan'}
                                    </Button>
                                </div>
                            )}
                        </Form>
                    </CardContent>
                </Card>

                <Card>
                    <CardHeader>
                        <CardTitle className="text-base">Ganti password</CardTitle>
                        <CardDescription>Perangkat lain otomatis keluar setelah password diganti.</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Form action="/profile/password" method="put">
                            {({ errors, processing }) => (
                                <div className="space-y-4">
                                    <div className="space-y-1.5">
                                        <Label htmlFor="current_password">Password saat ini</Label>
                                        <Input id="current_password" name="current_password" type="password" required />
                                        {errors.current_password && (
                                            <p className="text-xs text-red-600">{errors.current_password}</p>
                                        )}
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
                                    <Button type="submit" disabled={processing}>
                                        {processing ? 'Menyimpan...' : 'Ganti password'}
                                    </Button>
                                </div>
                            )}
                        </Form>
                    </CardContent>
                </Card>
            </div>
        </AppLayout>
    );
}
