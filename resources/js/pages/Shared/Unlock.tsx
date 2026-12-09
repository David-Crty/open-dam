import { Form, Head } from '@inertiajs/react';

import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AuthLayout from '@/layouts/auth-layout';

interface Share {
    token: string;
    name: string;
    allow_download: boolean;
}

export interface Props {
    share: Share;
}

export default function SharedUnlock({ share }: Props) {
    return (
        <AuthLayout title={share.name} description="This link is protected. Enter the password you were given.">
            <Head title={share.name} />
            <Form action={`/s/${share.token}/unlock`} method="post" className="flex flex-col gap-4" resetOnError>
                {({ errors, processing }) => (
                    <>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="password">Password</Label>
                            <Input id="password" name="password" type="password" required autoFocus />
                            <InputError message={errors.password} />
                        </div>
                        <Button type="submit" disabled={processing}>
                            Open
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
