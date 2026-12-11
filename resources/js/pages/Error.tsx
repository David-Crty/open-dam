import { Head, Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-svh flex-col items-center justify-center gap-4 p-6 text-center grain">
            <Head title={String(error.status)} />
            <p className="text-5xl font-semibold tabular-nums">{error.status}</p>
            <p className="max-w-md text-muted-foreground">{error.message}</p>
            <Button asChild variant="outline">
                <Link href="/library">Back to the library</Link>
            </Button>
        </div>
    );
}
