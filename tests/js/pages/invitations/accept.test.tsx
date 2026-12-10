import { screen } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Invitations/Accept/default';
import { lastVisit, renderPage } from '@tests/render-page';
import InvitationAccept from '@/pages/Invitations/Accept';

describe('invitation', () => {
    it('says who is joining with which role, and creates the account', async () => {
        const { user, visit } = renderPage(InvitationAccept, { props, shared, url: `/invitations/${props.token}` });

        expect(screen.getByText(props.email, { exact: false })).toBeInTheDocument();
        expect(screen.getByText('Editor')).toBeInTheDocument();
        expect(screen.getByText(`Join ${props.organization}`)).toBeInTheDocument();

        await user.type(screen.getByLabelText('Your name'), 'Grace');
        await user.type(screen.getByLabelText('Password'), 'correct-horse');
        await user.type(screen.getByLabelText('Confirm password'), 'correct-horse');
        await user.click(screen.getByRole('button', { name: 'Create my account' }));

        expect(lastVisit(visit)).toEqual({
            url: `/invitations/${props.token}`,
            method: 'post',
            data: { name: 'Grace', password: 'correct-horse', password_confirmation: 'correct-horse' },
        });
    });
});
