import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { keepPagesFresh } from '@/lib/freshness';

void createInertiaApp({
    title: (title) => (title ? `${title} · Open DAM` : 'Open DAM'),
    serverHead: true,
    progress: {
        color: 'var(--primary)',
    },
});

if (typeof window !== 'undefined') {
    keepPagesFresh();
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
