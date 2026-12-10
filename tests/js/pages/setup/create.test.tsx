import { screen } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Setup/Create/default';
import { lastVisit, renderPage } from '@tests/render-page';
import SetupCreate from '@/pages/Setup/Create';

describe('setup', () => {
    it('creates the first administrator', async () => {
        const { user, visit } = renderPage(SetupCreate, { props, shared, url: '/setup' });

        await user.type(screen.getByLabelText('Name'), 'Ada');
        await user.type(screen.getByLabelText('Email'), 'ada@example.com');
        await user.type(screen.getByLabelText('Password'), 'correct-horse');
        await user.type(screen.getByLabelText('Confirm password'), 'correct-horse');
        await user.click(screen.getByRole('button', { name: 'Create administrator' }));

        expect(lastVisit(visit)).toEqual({
            url: '/setup',
            method: 'post',
            data: {
                name: 'Ada',
                email: 'ada@example.com',
                password: 'correct-horse',
                password_confirmation: 'correct-horse',
                sample_library: '1',
            },
        });
    });

    it('can skip the sample library', async () => {
        const { user, visit } = renderPage(SetupCreate, { props, shared, url: '/setup' });

        await user.type(screen.getByLabelText('Name'), 'Ada');
        await user.type(screen.getByLabelText('Email'), 'ada@example.com');
        await user.type(screen.getByLabelText('Password'), 'correct-horse');
        await user.type(screen.getByLabelText('Confirm password'), 'correct-horse');
        await user.click(screen.getByLabelText('Add a sample library'));
        await user.click(screen.getByRole('button', { name: 'Create administrator' }));

        expect(lastVisit(visit)?.data).not.toHaveProperty('sample_library');
    });

    it('shows validation errors and clears the passwords', async () => {
        const { user, visit } = renderPage(SetupCreate, { props, shared, url: '/setup' });
        visit.mockImplementation((_url, options) =>
            options?.onError?.({ password: 'The password must be at least 8 characters.' }),
        );

        await user.type(screen.getByLabelText('Name'), 'Ada');
        await user.type(screen.getByLabelText('Email'), 'ada@example.com');
        await user.type(screen.getByLabelText('Password'), 'short');
        await user.type(screen.getByLabelText('Confirm password'), 'short');
        await user.click(screen.getByRole('button', { name: 'Create administrator' }));

        expect(await screen.findByText('The password must be at least 8 characters.')).toBeInTheDocument();
        expect(screen.getByLabelText('Password')).toHaveValue('');
    });
});
