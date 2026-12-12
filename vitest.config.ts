import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

// Dates and relative times format in the default locale, so pin it for every machine.
process.env.LANG = process.env.LC_ALL = 'en_US.UTF-8';

export default defineConfig({
    plugins: [react()],
    resolve: {
        alias: {
            '@tests': '/tests/js',
            '@': '/resources/js',
        },
    },
    test: {
        environment: 'jsdom',
        globals: true,
        include: ['tests/js/**/*.test.{ts,tsx}'],
        setupFiles: ['tests/js/setup.ts'],
        css: false,
        coverage: {
            provider: 'v8',
            include: ['resources/js/**/*.{ts,tsx}'],
            exclude: ['resources/js/components/ui/**', 'resources/js/types/**', 'resources/js/app.tsx'],
            reporter: ['text-summary', 'lcov'],
            // Set from the first suite; only ever raise these.
            thresholds: { statements: 92, branches: 87, functions: 88, lines: 94 },
            reportsDirectory: 'coverage/js',
        },
    },
});
