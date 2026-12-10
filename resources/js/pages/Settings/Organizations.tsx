import { Form, router, useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import ConfirmButton from '@/components/confirm-button';
import InputError from '@/components/input-error';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import SettingsLayout from '@/layouts/settings-layout';
import { formatDate } from '@/lib/format';

interface Organization {
    id: number;
    name: string;
    is_default: boolean;
    members_count: number;
    assets_count: number;
    created_at: string;
}

export interface Props {
    organizations: Organization[];
}

export default function Organizations({ organizations }: Props) {
    return (
        <SettingsLayout title="Organizations">
            <Card>
                <CardHeader>
                    <CardTitle>Create an organization</CardTitle>
                    <CardDescription>
                        Each organization has its own library, storage, presets, share links, and members. As a super
                        admin, you can switch into any of them.
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <Form action="/settings/organizations" method="post" resetOnSuccess className="flex flex-col gap-1">
                        {({ errors, processing }) => (
                            <>
                                <div className="flex gap-2">
                                    <Input name="name" placeholder="Organization name" required />
                                    <Button type="submit" disabled={processing}>
                                        Create
                                    </Button>
                                </div>
                                <InputError message={errors.name} />
                            </>
                        )}
                    </Form>
                </CardContent>
            </Card>

            <div className="rounded-xl border">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead>Organization</TableHead>
                            <TableHead>Members</TableHead>
                            <TableHead>Assets</TableHead>
                            <TableHead />
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {organizations.map((organization) => (
                            <TableRow key={organization.id}>
                                <TableCell>
                                    <p className="flex items-center gap-2 font-medium">
                                        {organization.name}
                                        {organization.is_default && <Badge variant="secondary">Default</Badge>}
                                    </p>
                                    <p className="text-xs text-muted-foreground">
                                        Created {formatDate(organization.created_at)}
                                    </p>
                                </TableCell>
                                <TableCell>{organization.members_count}</TableCell>
                                <TableCell>{organization.assets_count}</TableCell>
                                <TableCell className="text-right whitespace-nowrap">
                                    <RenameDialog organization={organization} />
                                    {!organization.is_default && (
                                        <ConfirmButton
                                            trigger={
                                                <Button variant="ghost" size="sm">
                                                    Delete
                                                </Button>
                                            }
                                            title={`Delete ${organization.name}?`}
                                            description={`Its ${organization.assets_count} assets and their files, its folders, presets, share links, storage locations, and memberships are deleted for good. Members who belong nowhere else can no longer sign in.`}
                                            action="Delete organization"
                                            onConfirm={() =>
                                                router.delete(`/settings/organizations/${organization.id}`, {
                                                    preserveScroll: true,
                                                })
                                            }
                                        />
                                    )}
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            </div>
        </SettingsLayout>
    );
}

function RenameDialog({ organization }: { organization: Organization }) {
    const [open, setOpen] = useState(false);
    const form = useForm({ name: organization.name });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put(`/settings/organizations/${organization.id}`, {
            preserveScroll: true,
            onSuccess: () => setOpen(false),
        });
    }

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
                <Button variant="ghost" size="sm">
                    Rename
                </Button>
            </DialogTrigger>
            <DialogContent>
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <DialogHeader>
                        <DialogTitle>Rename {organization.name}</DialogTitle>
                        <DialogDescription>Members see the new name right away.</DialogDescription>
                    </DialogHeader>
                    <div className="flex flex-col gap-1">
                        <Input
                            aria-label="Name"
                            value={form.data.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                            required
                        />
                        <InputError message={form.errors.name} />
                    </div>
                    <DialogFooter>
                        <Button type="submit" disabled={form.processing}>
                            Save
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}
