import { Form, usePage } from '@inertiajs/react';

import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import SettingsLayout from '@/layouts/settings-layout';
import { roleLabel } from '@/lib/format';
import type { SharedProps } from '@/types';

export type Props = Record<string, never>;

export default function Profile() {
    const auth = usePage<SharedProps>().props.auth!;
    const user = auth.user;
    const standing = auth.role
        ? `You're ${roleLabel(auth.role)} in ${auth.organization.name}`
        : `You're not a member of ${auth.organization.name}`;

    return (
        <SettingsLayout title="Profile">
            <Card>
                <CardHeader>
                    <CardTitle>Your details</CardTitle>
                    <CardDescription>
                        {standing}
                        {user.is_super_admin ? ', and a super admin of every organization.' : '.'}
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <Form
                        action="/settings/profile"
                        method="patch"
                        className="flex flex-col gap-4"
                        options={{ preserveScroll: true }}
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="name">Name</Label>
                                    <Input id="name" name="name" defaultValue={user.name} required />
                                    <InputError message={errors.name} />
                                </div>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="email">Email</Label>
                                    <Input id="email" name="email" type="email" defaultValue={user.email} required />
                                    <InputError message={errors.email} />
                                </div>
                                <Button type="submit" disabled={processing} className="self-start">
                                    Save
                                </Button>
                            </>
                        )}
                    </Form>
                </CardContent>
            </Card>
            <Card>
                <CardHeader>
                    <CardTitle>Password</CardTitle>
                    <CardDescription>Changing it signs you out of your other devices.</CardDescription>
                </CardHeader>
                <CardContent>
                    <Form
                        action="/settings/password"
                        method="put"
                        className="flex flex-col gap-4"
                        options={{ preserveScroll: true }}
                        resetOnSuccess
                        resetOnError
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="current_password">Current password</Label>
                                    <Input
                                        id="current_password"
                                        name="current_password"
                                        type="password"
                                        autoComplete="current-password"
                                    />
                                    <InputError message={errors.current_password} />
                                </div>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="password">New password</Label>
                                    <Input id="password" name="password" type="password" autoComplete="new-password" />
                                    <InputError message={errors.password} />
                                </div>
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="password_confirmation">Confirm new password</Label>
                                    <Input
                                        id="password_confirmation"
                                        name="password_confirmation"
                                        type="password"
                                        autoComplete="new-password"
                                    />
                                </div>
                                <Button type="submit" disabled={processing} className="self-start">
                                    Change password
                                </Button>
                            </>
                        )}
                    </Form>
                </CardContent>
            </Card>
        </SettingsLayout>
    );
}
