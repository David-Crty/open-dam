import type { ReactNode } from 'react';

import InputError from '@/components/input-error';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { cn } from '@/lib/utils';

/** A labelled form control with its hint and validation error. */
export default function Field({
    id,
    label,
    error,
    hint,
    className,
    children,
}: {
    id: string;
    label: string;
    error?: string;
    hint?: ReactNode;
    className?: string;
    children: ReactNode;
}) {
    return (
        <div className={cn('flex min-w-0 flex-col gap-2', className)}>
            <Label htmlFor={id}>{label}</Label>
            {children}
            {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
            <InputError message={error} />
        </div>
    );
}

/** A switch with a label and a sentence explaining what turning it on does. */
export function SwitchField({
    id,
    label,
    description,
    checked,
    onCheckedChange,
    disabled,
    error,
}: {
    id: string;
    label: string;
    description: ReactNode;
    checked: boolean;
    onCheckedChange: (checked: boolean) => void;
    disabled?: boolean;
    error?: string;
}) {
    return (
        <div className="flex flex-col gap-2">
            <div className="flex items-start gap-3">
                <Switch
                    id={id}
                    checked={checked}
                    onCheckedChange={onCheckedChange}
                    disabled={disabled}
                    className="mt-0.5"
                />
                <div className="flex flex-col gap-1">
                    <Label htmlFor={id}>{label}</Label>
                    <p className="text-xs text-muted-foreground">{description}</p>
                </div>
            </div>
            <InputError message={error} />
        </div>
    );
}
