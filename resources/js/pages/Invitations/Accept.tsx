import { Form, Head } from '@inertiajs/react';

import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AuthLayout from '@/layouts/auth-layout';
import { roleLabel } from '@/lib/format';

export interface Props {
    token: string;
    email: string;
    role: string;
    organization: string;
}

export default function InvitationAccept({ token, email, role, organization }: Props) {
    return (
        <AuthLayout
            title={`Join ${organization}`}
            description={
                <>
                    You're joining <strong>{organization}</strong> as <strong>{roleLabel(role)}</strong> with {email}.
                </>
            }
        >
            <Head title="Accept invitation" />
            <Form
                action={`/invitations/${token}`}
                method="post"
                className="flex flex-col gap-4"
                resetOnError={['password', 'password_confirmation']}
            >
                {({ errors, processing }) => (
                    <>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="name">Your name</Label>
                            <Input id="name" name="name" autoComplete="name" required autoFocus />
                            <InputError message={errors.name} />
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
                        <Button type="submit" disabled={processing}>
                            Create my account
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
