import { screen, within } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Settings/Members/default';
import { lastVisit, renderPage } from '@tests/render-page';
import Members from '@/pages/Settings/Members';

const row = (text: string) => within(screen.getByText(text).closest('tr')!);
const vic = props.members.find((member) => member.name === 'Vic Viewer')!;
const invitation = props.invitations[0]!;
const render = (flash = {}) => renderPage(Members, { props, shared, url: '/settings/members', flash });

describe('members', () => {
    it('lists members with their roles, and pending invitations', () => {
        render();

        expect(screen.getByText('Invite someone to Default')).toBeInTheDocument();
        expect(row('(you)').getByRole('combobox')).toBeDisabled();
        expect(row('(you)').queryByRole('button', { name: 'Remove' })).not.toBeInTheDocument();
        expect(row('Vic Viewer').getByRole('combobox')).toHaveTextContent('Viewer');
        expect(row('new@example.com').getByText('Editor')).toBeInTheDocument();
        expect(screen.getByText('Browse and download')).toBeInTheDocument();
    });

    it('describes custom roles by their permissions', () => {
        const roles = [
            ...props.roles,
            { id: 99, name: 'Uploader', built_in: false, permissions: ['upload-assets' as const] },
        ];
        renderPage(Members, { props: { ...props, roles }, shared, url: '/settings/members' });

        expect(screen.getByText('Custom role with 1 permission')).toBeInTheDocument();
    });

    it('invites someone by email', async () => {
        const { user, visit } = render();

        await user.type(screen.getByPlaceholderText('name@company.com'), 'grace@example.com');
        await user.click(screen.getByRole('button', { name: 'Send invitation' }));

        expect(lastVisit(visit)).toEqual({
            url: '/settings/invitations',
            method: 'post',
            data: { email: 'grace@example.com', role: 'editor' },
        });
    });

    it('shows the invitation link to send by hand, from the flash', () => {
        render({ invitation_url: 'http://localhost/invitations/abc' });

        expect(screen.getByText('Invitation sent')).toBeInTheDocument();
        expect(screen.getByText('http://localhost/invitations/abc')).toBeInTheDocument();
    });

    it("changes a member's role", async () => {
        const { user, visit } = render();

        await user.click(row('Vic Viewer').getByRole('combobox'));
        await user.click(screen.getByRole('option', { name: 'Editor' }));

        expect(lastVisit(visit)).toEqual({
            url: `/settings/members/${vic.id}`,
            method: 'patch',
            data: { role: 'editor' },
        });
    });

    it('removes a member after confirming, and cancels an invitation', async () => {
        const { user, visit } = render();

        await user.click(row('Vic Viewer').getByRole('button', { name: 'Remove' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Remove' }));
        expect(lastVisit(visit)).toEqual({ url: `/settings/members/${vic.id}`, method: 'delete', data: {} });

        await user.click(row('new@example.com').getByRole('button', { name: 'Cancel invitation' }));
        expect(lastVisit(visit)).toEqual({ url: `/settings/invitations/${invitation.id}`, method: 'delete', data: {} });
    });
});
