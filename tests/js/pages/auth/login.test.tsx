import { screen } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Auth/Login/default';
import { lastVisit, renderPage } from '@tests/render-page';
import Login from '@/pages/Auth/Login';

describe('login', () => {
    it('signs in with email, password, and remember me', async () => {
        const { user, visit } = renderPage(Login, { props, shared, url: '/login' });

        await user.type(screen.getByLabelText('Email'), 'ada@example.com');
        await user.type(screen.getByLabelText('Password'), 'secret');
        await user.click(screen.getByRole('checkbox', { name: 'Remember me' }));
        await user.click(screen.getByRole('button', { name: 'Log in' }));

        expect(lastVisit(visit)).toEqual({
            url: '/login',
            method: 'post',
            data: { email: 'ada@example.com', password: 'secret', remember: '1' },
        });
    });

    it('shows the error the server returns for the email, and clears the password', async () => {
        const { user, visit } = renderPage(Login, { props, shared, url: '/login' });
        visit.mockImplementation((_url, options) =>
            options?.onError?.({ email: 'These credentials do not match our records.' }),
        );

        await user.type(screen.getByLabelText('Email'), 'ada@example.com');
        await user.type(screen.getByLabelText('Password'), 'wrong');
        await user.click(screen.getByRole('button', { name: 'Log in' }));

        expect(await screen.findByText('These credentials do not match our records.')).toBeInTheDocument();
        expect(screen.getByLabelText('Password')).toHaveValue('');
    });
});
