import { screen } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Settings/Profile/default';
import { lastVisit, renderPage } from '@tests/render-page';
import Profile from '@/pages/Settings/Profile';

describe('profile', () => {
    it('updates the name and email', async () => {
        const { user, visit } = renderPage(Profile, { props, shared, url: '/settings/profile' });

        expect(screen.getByText("You're editor on this workspace.")).toBeInTheDocument();
        await user.clear(screen.getByLabelText('Name'));
        await user.type(screen.getByLabelText('Name'), 'Ada King');
        await user.click(screen.getByRole('button', { name: 'Save' }));

        expect(lastVisit(visit)).toEqual({
            url: '/settings/profile',
            method: 'patch',
            data: { name: 'Ada King', email: 'ada@example.com' },
        });
    });

    it('changes the password', async () => {
        const { user, visit } = renderPage(Profile, { props, shared, url: '/settings/profile' });

        await user.type(screen.getByLabelText('Current password'), 'old-password');
        await user.type(screen.getByLabelText('New password'), 'new-password');
        await user.type(screen.getByLabelText('Confirm new password'), 'new-password');
        await user.click(screen.getByRole('button', { name: 'Change password' }));

        expect(lastVisit(visit)).toEqual({
            url: '/settings/password',
            method: 'put',
            data: { current_password: 'old-password', password: 'new-password', password_confirmation: 'new-password' },
        });
    });
});
