export function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    const units = ['KB', 'MB', 'GB', 'TB'];
    let value = bytes / 1024;
    let unit = 0;
    while (value >= 1024 && unit < units.length - 1) {
        value /= 1024;
        unit++;
    }
    return `${value.toFixed(value < 10 ? 1 : 0)} ${units[unit]}`;
}

export function formatDate(value: string | null | undefined): string {
    if (!value) return '—';
    return new Date(value).toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' });
}

export function formatDateTime(value: string | null | undefined): string {
    if (!value) return '—';
    return new Date(value).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
}

const RELATIVE_UNITS: [Intl.RelativeTimeFormatUnit, number][] = [
    ['year', 365 * 24 * 3600],
    ['month', 30 * 24 * 3600],
    ['week', 7 * 24 * 3600],
    ['day', 24 * 3600],
    ['hour', 3600],
    ['minute', 60],
];

/** How far a moment is from now, such as `2 days ago` or `in 3 hours`. */
export function formatRelative(value: string, now: number = Date.now()): string {
    const seconds = (new Date(value).getTime() - now) / 1000;
    const format = new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' });
    const [unit, size] = RELATIVE_UNITS.find(([, size]) => Math.abs(seconds) >= size) ?? ['second', 1];

    return Math.abs(seconds) < 60 ? format.format(0, 'second') : format.format(Math.trunc(seconds / size), unit);
}

export function roleLabel(role: string): string {
    return role.charAt(0).toUpperCase() + role.slice(1);
}

/** `name · 139 KB · 1366×720`, the line under an asset's title. */
export function fileSummary(
    name: string,
    file: { size: number; width?: number | null; height?: number | null },
): string {
    const dimensions = file.width && file.height ? ` · ${file.width}×${file.height}` : '';
    return `${name} · ${formatBytes(file.size)}${dimensions}`;
}
