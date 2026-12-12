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

    it.each([
        ['2026-12-10T11:59:40Z', 'now'],
        ['2026-12-10T11:59:00Z', '1 minute ago'],
        ['2026-12-10T09:00:00Z', '3 hours ago'],
        ['2026-12-09T11:00:00Z', 'yesterday'],
        ['2026-12-08T12:00:00Z', '2 days ago'],
        ['2026-12-11T13:00:00Z', 'tomorrow'],
        ['2026-12-13T12:00:00Z', 'in 3 days'],
    ])('says %s is %s from noon on Dec 10', (moment, expected) => {
        expect(formatRelative(moment, Date.parse('2026-12-10T12:00:00Z'))).toBe(expected);
    });

    it('capitalizes roles', () => {
        expect(roleLabel('editor')).toBe('Editor');
    });
});
