import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

void createInertiaApp({
    title: (title) => (title ? `${title} · Open DAM` : 'Open DAM'),
    serverHead: true,
    progress: {
        color: 'var(--primary)',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
