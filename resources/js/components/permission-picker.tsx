import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import type { Permission, PermissionInfo } from '@/types';

/** Checkboxes for the permission catalogue, by group. Permissions outside `available` can't be picked. */
export default function PermissionPicker({
    permissions,
    value,
    onChange,
    available,
    idPrefix = 'permission',
}: {
    permissions: PermissionInfo[];
    value: Permission[];
    onChange: (value: Permission[]) => void;
    available?: Permission[];
    idPrefix?: string;
}) {
    const groups = [...new Set(permissions.map((permission) => permission.group))];

    function toggle(name: Permission, checked: boolean) {
        onChange(checked ? [...value, name] : value.filter((permission) => permission !== name));
    }

    return (
        <div className="flex flex-col gap-4">
            {groups.map((group) => (
                <fieldset key={group} className="flex flex-col gap-3">
                    <legend className="mb-2 text-xs font-medium text-muted-foreground uppercase">{group}</legend>
                    {permissions
                        .filter((permission) => permission.group === group)
                        .map((permission) => {
                            const id = `${idPrefix}-${permission.name}`;
                            const disabled = available !== undefined && !available.includes(permission.name);
                            return (
                                <div key={permission.name} className="flex items-start gap-3">
                                    <Checkbox
                                        id={id}
                                        checked={value.includes(permission.name)}
                                        disabled={disabled}
                                        onCheckedChange={(checked) => toggle(permission.name, checked === true)}
                                    />
                                    <div className="grid gap-0.5 leading-tight">
                                        <Label htmlFor={id} className={disabled ? 'opacity-50' : undefined}>
                                            {permission.label}
                                        </Label>
                                        <p className="text-xs text-muted-foreground">{permission.description}</p>
                                    </div>
                                </div>
                            );
                        })}
                </fieldset>
            ))}
        </div>
    );
}
