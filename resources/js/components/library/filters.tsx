import { Check, ChevronDown, Search, X } from 'lucide-react';
import { type FormEvent, type ReactNode, useState } from 'react';

import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/utils';
import type { AssetKind, Person } from '@/types';

export type Modified = 'today' | 'past_week' | 'past_month' | 'this_year' | 'last_year';

export interface LibraryFilters {
    q: string | null;
    kind: AssetKind | null;
    tag: string | null;
    uploader: number | null;
    modified: Modified | null;
}

const KINDS: Record<AssetKind, string> = {
    image: 'Images',
    video: 'Videos',
    audio: 'Audio',
    document: 'Documents',
    other: 'Other',
};

function modifiedOptions(): Record<Modified, string> {
    const year = new Date().getFullYear();
    return {
        today: 'Today',
        past_week: 'Last 7 days',
        past_month: 'Last 30 days',
        this_year: `This year (${year})`,
        last_year: `Last year (${year - 1})`,
    };
}

export default function Filters({
    filters,
    people,
    onChange,
}: {
    filters: LibraryFilters;
    people: Person[];
    onChange: (overrides: Partial<LibraryFilters>) => void;
}) {
    const [query, setQuery] = useState(filters.q ?? '');
    const modified = modifiedOptions();
    const uploader = people.find((person) => person.id === filters.uploader);
    const filtering = Object.values(filters).some((value) => value !== null && value !== '');

    function submit(event: FormEvent) {
        event.preventDefault();
        onChange({ q: query || null });
    }

    return (
        <div className="flex flex-wrap items-center gap-2">
            <form onSubmit={submit} className="relative w-full sm:w-72">
                <Search className="absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
                <Input
                    value={query}
                    onChange={(event) => setQuery(event.target.value)}
                    placeholder="Search titles and file names"
                    className="pl-8"
                />
            </form>
            <FilterChip
                label="Type"
                value={filters.kind ? KINDS[filters.kind] : null}
                onClear={() => onChange({ kind: null })}
            >
                <DropdownMenuRadioGroup
                    value={filters.kind ?? ''}
                    onValueChange={(kind) => onChange({ kind: kind as AssetKind })}
                >
                    {Object.entries(KINDS).map(([kind, label]) => (
                        <DropdownMenuRadioItem key={kind} value={kind}>
                            {label}
                        </DropdownMenuRadioItem>
                    ))}
                </DropdownMenuRadioGroup>
            </FilterChip>
            <FilterChip
                label="People"
                value={uploader?.name ?? (filters.uploader ? 'Someone else' : null)}
                onClear={() => onChange({ uploader: null })}
            >
                {people.length === 0 ? (
                    <p className="px-2 py-1.5 text-sm text-muted-foreground">Nobody has uploaded assets yet.</p>
                ) : (
                    <DropdownMenuRadioGroup
                        value={String(filters.uploader ?? '')}
                        onValueChange={(id) => onChange({ uploader: Number(id) })}
                    >
                        {people.map((person) => (
                            <DropdownMenuRadioItem key={person.id} value={String(person.id)}>
                                <span className="flex flex-col">
                                    <span>{person.name}</span>
                                    <span className="text-xs text-muted-foreground">{person.email}</span>
                                </span>
                            </DropdownMenuRadioItem>
                        ))}
                    </DropdownMenuRadioGroup>
                )}
            </FilterChip>
            <FilterChip
                label="Modified"
                value={filters.modified ? modified[filters.modified] : null}
                onClear={() => onChange({ modified: null })}
            >
                <DropdownMenuRadioGroup
                    value={filters.modified ?? ''}
                    onValueChange={(value) => onChange({ modified: value as Modified })}
                >
                    {Object.entries(modified).map(([value, label]) => (
                        <DropdownMenuRadioItem key={value} value={value}>
                            {label}
                        </DropdownMenuRadioItem>
                    ))}
                </DropdownMenuRadioGroup>
            </FilterChip>
            {filters.tag && (
                <ActiveChip label={`Tag: ${filters.tag}`} name="Tag" onClear={() => onChange({ tag: null })} />
            )}
            {filtering && (
                <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => {
                        setQuery('');
                        onChange({ q: null, kind: null, tag: null, uploader: null, modified: null });
                    }}
                >
                    Clear filters
                </Button>
            )}
        </div>
    );
}

function FilterChip({
    label,
    value,
    onClear,
    children,
}: {
    label: string;
    value: string | null;
    onClear: () => void;
    children: ReactNode;
}) {
    const menu = (trigger: ReactNode) => (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>{trigger}</DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="min-w-48">
                {children}
            </DropdownMenuContent>
        </DropdownMenu>
    );

    if (value === null) {
        return menu(
            <button type="button" className={cn(chip, 'border pr-2 hover:bg-muted')}>
                {label}
                <ChevronDown className="size-4 text-muted-foreground" />
            </button>,
        );
    }

    return (
        <span className={cn(chip, 'gap-0 bg-brand-subtle text-brand p-0')}>
            {menu(
                <button
                    type="button"
                    aria-label={`${label}: ${value}`}
                    className="flex h-full items-center gap-1.5 rounded-l-lg pl-2.5 hover:bg-primary/10"
                >
                    <Check className="size-4" />
                    {value}
                </button>,
            )}
            <ClearButton label={label} onClear={onClear} />
        </span>
    );
}

function ActiveChip({ label, name, onClear }: { label: string; name: string; onClear: () => void }) {
    return (
        <span className={cn(chip, 'gap-0 bg-brand-subtle text-brand p-0 pl-3')}>
            {label}
            <ClearButton label={name} onClear={onClear} />
        </span>
    );
}

function ClearButton({ label, onClear }: { label: string; onClear: () => void }) {
    return (
        <button
            type="button"
            onClick={onClear}
            aria-label={`Clear ${label.toLowerCase()} filter`}
            className="flex h-full items-center rounded-r-lg px-2 hover:bg-primary/10"
        >
            <X className="size-3.5" />
        </button>
    );
}

const chip = 'inline-flex h-8 items-center gap-1.5 rounded-lg px-3 text-sm font-medium transition-colors';
