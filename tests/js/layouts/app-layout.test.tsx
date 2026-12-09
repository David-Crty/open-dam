import { screen, within } from '@testing-library/react';

import { props as libraryProps, shared as editorShared } from '@tests/fixtures/Library/Index/default';
import { shared as adminShared } from '@tests/fixtures/Settings/Users/default';
import { lastVisit, renderPage } from '@tests/render-page';
import AppLayout from '@/layouts/app-layout';

function Page() {
    return <AppLayout header={<span>Header</span>}>Content</AppLayout>;
}

describe('app layout', () => {
    it('shows the settings only administrators manage', () => {
        const { unmount } = renderPage(Page, { props: {}, shared: editorShared, url: '/library' });
        expect(screen.getByRole('link', { name: 'Library' })).toHaveAttribute('data-active', 'true');
        expect(screen.queryByRole('link', { name: 'Team' })).not.toBeInTheDocument();
        expect(screen.queryByRole('link', { name: 'Storage' })).not.toBeInTheDocument();
        unmount();

        renderPage(Page, { props: {}, shared: adminShared, url: '/settings/users' });
        expect(screen.getByRole('link', { name: 'Team' })).toHaveAttribute('href', '/settings/users');
        expect(screen.getByRole('link', { name: 'Storage' })).toHaveAttribute('href', '/settings/storage-locations');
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
