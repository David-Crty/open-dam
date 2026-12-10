import { Form, Head } from '@inertiajs/react';

import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AuthLayout from '@/layouts/auth-layout';

export type Props = Record<string, never>;

export default function SetupCreate() {
    return (
        <AuthLayout title="Welcome to Open DAM" description="Create the administrator account to finish setting up.">
            <Head title="Setup" />
            <Form
                action="/setup"
                method="post"
                className="flex flex-col gap-4"
                resetOnError={['password', 'password_confirmation']}
            >
                {({ errors, processing }) => (
                    <>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="name">Name</Label>
                            <Input id="name" name="name" autoComplete="name" required autoFocus />
                            <InputError message={errors.name} />
                        </div>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="email">Email</Label>
                            <Input id="email" name="email" type="email" autoComplete="email" required />
                            <InputError message={errors.email} />
                        </div>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="password">Password</Label>
                            <Input id="password" name="password" type="password" autoComplete="new-password" required />
                            <InputError message={errors.password} />
                        </div>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="password_confirmation">Confirm password</Label>
                            <Input
                                id="password_confirmation"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                            />
                        </div>
                        <div className="flex items-start gap-2">
                            <Checkbox
                                id="sample_library"
                                name="sample_library"
                                value="1"
                                defaultChecked
                                className="mt-0.5"
                            />
                            <div className="flex flex-col gap-1">
                                <Label htmlFor="sample_library">Add a sample library</Label>
                                <p className="text-xs text-muted-foreground">
                                    Ten public-domain images in three folders, and three presets to try. Delete them
                                    whenever you like.
                                </p>
                            </div>
                        </div>
                        <Button type="submit" disabled={processing}>
                            Create administrator
                        </Button>
                        <p className="text-center text-xs text-muted-foreground">
                            Files are stored on this server until you add S3 storage in the settings.
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
