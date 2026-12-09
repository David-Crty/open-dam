import { formatBytes, formatDate, roleLabel } from '@/lib/format';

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

    it('capitalizes roles', () => {
        expect(roleLabel('editor')).toBe('Editor');
    });
});
