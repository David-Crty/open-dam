import { screen, within } from '@testing-library/react';

import { props as libraryProps, shared as editorShared } from '@tests/fixtures/Library/Index/default';
import { shared as adminShared } from '@tests/fixtures/Settings/Members/default';
import { shared as superAdminShared } from '@tests/fixtures/Settings/Organizations/default';
import { lastVisit, renderPage } from '@tests/render-page';
import AppLayout from '@/layouts/app-layout';
import SettingsLayout from '@/layouts/settings-layout';

function Page() {
    return <AppLayout header={<span>Header</span>}>Content</AppLayout>;
}

describe('app layout', () => {
    it('shows the settings each role manages', () => {
        const { unmount } = renderPage(Page, { props: {}, shared: editorShared, url: '/library' });
        expect(screen.getByRole('link', { name: 'Library' })).toHaveAttribute('data-active', 'true');
        expect(screen.queryByRole('link', { name: 'Members' })).not.toBeInTheDocument();
        expect(screen.queryByRole('link', { name: 'Storage' })).not.toBeInTheDocument();
        expect(screen.queryByRole('link', { name: 'Organizations' })).not.toBeInTheDocument();
        unmount();

        renderPage(Page, { props: {}, shared: adminShared, url: '/settings/members' });
        expect(screen.getByRole('link', { name: 'Members' })).toHaveAttribute('href', '/settings/members');
        expect(screen.getByRole('link', { name: 'Storage' })).toHaveAttribute('href', '/settings/storage-locations');
        expect(screen.queryByRole('link', { name: 'Roles' })).not.toBeInTheDocument();
    });

    it('shows super admins the administration pages', () => {
        renderPage(Page, { props: {}, shared: superAdminShared, url: '/settings/organizations' });

        expect(screen.getByRole('link', { name: 'Organizations' })).toHaveAttribute('href', '/settings/organizations');
        expect(screen.getByRole('link', { name: 'Roles' })).toHaveAttribute('href', '/settings/roles');
    });

    it('names the organization, and switches between several', async () => {
        const { unmount } = renderPage(Page, { props: {}, shared: editorShared, url: '/library' });
        expect(screen.queryByRole('button', { name: 'Switch organization' })).not.toBeInTheDocument();
        expect(screen.getByText(editorShared.auth!.organization.name)).toBeInTheDocument();
        unmount();

        const acme = superAdminShared.auth!.organizations.find((organization) => organization.name === 'Acme')!;
        const { user, visit } = renderPage(Page, { props: {}, shared: superAdminShared, url: '/library' });
        await user.click(screen.getByRole('button', { name: 'Switch organization' }));
        await user.click(within(screen.getByRole('menu')).getByRole('menuitem', { name: 'Acme' }));

        expect(lastVisit(visit)).toEqual({
            url: '/current-organization',
            method: 'put',
            data: { organization_id: acme.id },
        });
    });

    it('shows the flash message as a toast', async () => {
        renderPage(Page, {
            props: libraryProps,
            shared: editorShared,
            url: '/library',
            flash: { toast: 'Asset saved.' },
        });

        expect(await screen.findByText('Asset saved.')).toBeInTheDocument();
    });

    it('logs out from the user menu', async () => {
        const { user, visit } = renderPage(Page, { props: {}, shared: editorShared, url: '/library' });

        await user.click(screen.getByRole('button', { name: new RegExp(editorShared.auth!.user.name) }));
        await user.click(within(screen.getByRole('menu')).getByRole('menuitem', { name: 'Log out' }));

        expect(lastVisit(visit)).toEqual({ url: '/logout', method: 'delete', data: {} });
    });
});

describe('settings layout', () => {
    it('lists the tabs the user may open', () => {
        renderPage(() => <SettingsLayout title="Profile">Content</SettingsLayout>, {
            props: {},
            shared: superAdminShared,
            url: '/settings/profile',
        });

        const tabs = ['Profile', 'API keys', 'Members', 'Storage', 'Organizations', 'Roles'];
        for (const tab of tabs) expect(screen.getAllByRole('link', { name: tab }).length).toBeGreaterThan(0);
    });
});
