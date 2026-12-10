import { router, useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { type FormEvent, type ReactNode, useState } from 'react';

import ConfirmButton from '@/components/confirm-button';
import InputError from '@/components/input-error';
import PermissionPicker from '@/components/permission-picker';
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
import { Label } from '@/components/ui/label';
import SettingsLayout from '@/layouts/settings-layout';
import { roleLabel } from '@/lib/format';
import type { Permission, PermissionInfo, RoleSummary } from '@/types';

export interface Props {
    roles: RoleSummary[];
    permissions: PermissionInfo[];
}

export default function Roles({ roles, permissions }: Props) {
    const label = (name: Permission) => permissions.find((permission) => permission.name === name)?.label ?? name;

    return (
        <SettingsLayout title="Roles">
            <div className="flex flex-wrap items-center gap-3">
                <p className="min-w-0 flex-1 text-sm text-muted-foreground">
                    Roles are shared by every organization; each organization decides who has which role.
                </p>
                <RoleDialog
                    permissions={permissions}
                    trigger={
                        <Button>
                            <Plus /> New role
                        </Button>
                    }
                />
            </div>
            {roles.map((role) => (
                <Card key={role.id}>
                    <CardHeader className="flex flex-row flex-wrap items-start gap-3">
                        <div className="min-w-0 flex-1">
                            <CardTitle className="flex items-center gap-2">
                                {roleLabel(role.name)}
                                {role.built_in && <Badge variant="secondary">Built-in</Badge>}
                            </CardTitle>
                            <CardDescription>
                                {role.permissions.length === 0
                                    ? 'No permissions: members only see that the organization exists.'
                                    : `${role.permissions.length} of ${permissions.length} permissions`}
                            </CardDescription>
                        </div>
                        {!role.built_in && (
                            <div className="flex gap-2">
                                <RoleDialog
                                    role={role}
                                    permissions={permissions}
                                    trigger={
                                        <Button variant="outline" size="sm">
                                            Edit
                                        </Button>
                                    }
                                />
                                <ConfirmButton
                                    trigger={
                                        <Button variant="ghost" size="sm">
                                            Delete
                                        </Button>
                                    }
                                    title={`Delete the ${role.name} role?`}
                                    description="Only roles nobody has, and no pending invitation offers, can be deleted."
                                    action="Delete role"
                                    onConfirm={() =>
                                        router.delete(`/settings/roles/${role.id}`, { preserveScroll: true })
                                    }
                                />
                            </div>
                        )}
                    </CardHeader>
                    <CardContent className="flex flex-wrap gap-1">
                        {role.permissions.map((permission) => (
                            <Badge key={permission} variant="outline">
                                {label(permission)}
                            </Badge>
                        ))}
                    </CardContent>
                </Card>
            ))}
        </SettingsLayout>
    );
}

function RoleDialog({
    role,
    permissions,
    trigger,
}: {
    role?: RoleSummary;
    permissions: PermissionInfo[];
    trigger: ReactNode;
}) {
    const [open, setOpen] = useState(false);
    const form = useForm({ name: role?.name ?? '', permissions: role?.permissions ?? ([] as Permission[]) });

    function submit(event: FormEvent) {
        event.preventDefault();
        const options = { preserveScroll: true, onSuccess: () => (setOpen(false), form.reset()) };
        if (role) form.put(`/settings/roles/${role.id}`, options);
        else form.post('/settings/roles', options);
    }

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>{trigger}</DialogTrigger>
            <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-lg">
                <form onSubmit={submit} className="flex flex-col gap-4">
                    <DialogHeader>
                        <DialogTitle>{role ? `Edit ${role.name}` : 'New role'}</DialogTitle>
                        <DialogDescription>
                            {role
                                ? 'Changes apply right away to everyone with this role, in every organization.'
                                : "A role's name can't change later."}
                        </DialogDescription>
                    </DialogHeader>
                    {!role && (
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="role-name">Name</Label>
                            <Input
                                id="role-name"
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                placeholder="Marketing"
                                required
                            />
                            <InputError message={form.errors.name} />
                        </div>
                    )}
                    <PermissionPicker
                        idPrefix={role ? `role-${role.id}` : 'new-role'}
                        permissions={permissions}
                        value={form.data.permissions}
                        onChange={(value) => form.setData('permissions', value)}
                    />
                    <InputError message={form.errors.permissions ?? (form.errors as Record<string, string>).role} />
                    <DialogFooter>
                        <Button type="submit" disabled={form.processing}>
                            {role ? 'Save role' : 'Create role'}
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}
