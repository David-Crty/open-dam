import { screen, within } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Settings/General/default';
import { lastVisit, renderPage } from '@tests/render-page';
import General from '@/pages/Settings/General';

describe('general settings', () => {
    it('saves the organization settings', async () => {
        const { user, visit } = renderPage(General, { props, shared, url: '/settings/general' });

        await user.click(screen.getByRole('combobox', { name: 'Default visibility' }));
        await user.click(screen.getByRole('option', { name: 'Private (signed URLs only)' }));
        await user.click(screen.getByRole('switch', { name: 'Require signed transformations' }));
        await user.clear(screen.getByLabelText('Keep trash for (days)'));
        await user.type(screen.getByLabelText('Keep trash for (days)'), '7');
        await user.click(screen.getByRole('button', { name: 'Save' }));

        expect(lastVisit(visit)).toEqual({
            url: '/settings/general',
            method: 'put',
            data: {
                ...props.settings,
                default_visibility: 'private',
                signed_transformations: true,
                trash_retention_days: 7,
            },
        });
    });

    it('copies the signing secret without showing it, and regenerates it once confirmed', async () => {
        const { user, visit } = renderPage(General, { props, shared, url: '/settings/general' });

        expect(screen.queryByText(props.signing_secret)).not.toBeInTheDocument();
        expect(screen.getByText(props.signing_secret.slice(-4), { exact: false })).toBeInTheDocument();
        await user.click(screen.getByRole('button', { name: 'Copy' }));
        await expect(navigator.clipboard.readText()).resolves.toBe(props.signing_secret);

        await user.click(screen.getByRole('button', { name: 'Regenerate' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Regenerate' }));

        expect(lastVisit(visit)).toEqual({ url: '/settings/signing-secret', method: 'post', data: {} });
    });

    it('explains that the server must allow dynamic images first', () => {
        renderPage(General, { props, shared, url: '/settings/general' });

        expect(screen.getByRole('switch', { name: 'Serve dynamic images' })).toBeDisabled();
        expect(screen.getByText(/A super admin can allow it/)).toBeInTheDocument();
        expect(screen.getByText(`The server allows up to ${props.limits.max_upload_mb} MB.`)).toBeInTheDocument();
    });

    it('lets members turn dynamic images on once the server allows them', async () => {
        const allowed = { ...props, limits: { ...props.limits, dynamic_images: true } };
        const { user, visit } = renderPage(General, { props: allowed, shared, url: '/settings/general' });

        await user.click(screen.getByRole('switch', { name: 'Serve dynamic images' }));
        await user.click(screen.getByRole('button', { name: 'Save' }));

        expect(lastVisit(visit).data.dynamic_images).toBe(true);
    });
});
