import { formatBytes, formatDate, formatRelative, roleLabel } from '@/lib/format';

describe('format', () => {
    it('formats byte counts in readable units', () => {
        expect(formatBytes(512)).toBe('512 B');
        expect(formatBytes(1536)).toBe('1.5 KB');
        expect(formatBytes(25 * 1024 * 1024)).toBe('25 MB');
        expect(formatBytes(3 * 1024 ** 4)).toBe('3.0 TB');
    });

    it('formats missing dates as a dash', () => {
        expect(formatDate(null)).toBe('—');
        expect(formatDate('2026-12-09T10:00:00Z')).toMatch(/2026/);
    });

    it('says how long ago or how soon a moment is', () => {
        const now = Date.parse('2026-12-10T12:00:00Z');

        expect(formatRelative('2026-12-10T11:59:40Z', now)).toBe('now');
        expect(formatRelative('2026-12-10T09:00:00Z', now)).toBe('3 hours ago');
        expect(formatRelative('2026-12-08T12:00:00Z', now)).toBe('2 days ago');
        expect(formatRelative('2026-12-13T12:00:00Z', now)).toBe('in 3 days');
    });

    it('capitalizes roles', () => {
        expect(roleLabel('editor')).toBe('Editor');
    });
});
