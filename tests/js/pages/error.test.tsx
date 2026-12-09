import { render, screen } from '@testing-library/react';

import Error from '@/pages/Error';

vi.mock('@inertiajs/react', async (importOriginal) => ({
    ...(await importOriginal<typeof import('@inertiajs/react')>()),
    Head: () => null,
    Link: ({ href, children }: { href: string; children: React.ReactNode }) => <a href={href}>{children}</a>,
}));

describe('error page', () => {
    it('shows the status and message, with a way back', () => {
        render(<Error error={{ status: 404, message: 'Not Found' }} />);

        expect(screen.getByText('404')).toBeInTheDocument();
        expect(screen.getByText('Not Found')).toBeInTheDocument();
        expect(screen.getByRole('link', { name: 'Back to the library' })).toHaveAttribute('href', '/library');
    });
});
