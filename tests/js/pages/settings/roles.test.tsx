import { screen, within } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Settings/Roles/default';
import { lastVisit, renderPage } from '@tests/render-page';
import Roles from '@/pages/Settings/Roles';
import type { RoleSummary } from '@/types';

const custom: RoleSummary = { id: 42, name: 'Uploader', built_in: false, permissions: ['upload-assets'] };
const render = (roles = props.roles) =>
    renderPage(Roles, { props: { ...props, roles }, shared, url: '/settings/roles' });
const card = (name: string) => within(screen.getByText(name).closest('[data-slot="card"]')! as HTMLElement);

describe('roles', () => {
    it('lists roles with their permissions, and locks built-in ones', () => {
        render([...props.roles, custom]);

        expect(card('Admin').getByText('Built-in')).toBeInTheDocument();
        expect(card('Admin').queryByRole('button', { name: 'Edit' })).not.toBeInTheDocument();
        expect(card('Viewer').getByText('View assets')).toBeInTheDocument();
        expect(card('Uploader').getByText('Upload assets')).toBeInTheDocument();
        expect(card('Uploader').getByRole('button', { name: 'Edit' })).toBeInTheDocument();
    });

    it('creates a role from the catalogue', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('button', { name: 'New role' }));
        const dialog = within(screen.getByRole('dialog'));
        await user.type(dialog.getByLabelText('Name'), 'Marketing');
        await user.click(dialog.getByRole('checkbox', { name: 'View assets' }));
        await user.click(dialog.getByRole('checkbox', { name: 'Share assets' }));
        await user.click(dialog.getByRole('button', { name: 'Create role' }));

        expect(lastVisit(visit)).toEqual({
            url: '/settings/roles',
            method: 'post',
            data: { name: 'Marketing', permissions: ['view-assets', 'share-assets'] },
        });
    });

    it('edits and deletes custom roles', async () => {
        const { user, visit } = render([...props.roles, custom]);

        await user.click(card('Uploader').getByRole('button', { name: 'Edit' }));
        const dialog = within(screen.getByRole('dialog'));
        await user.click(dialog.getByRole('checkbox', { name: 'Upload assets' }));
        await user.click(dialog.getByRole('checkbox', { name: 'Edit assets' }));
        await user.click(dialog.getByRole('button', { name: 'Save role' }));
        expect(lastVisit(visit)).toEqual({
            url: `/settings/roles/${custom.id}`,
            method: 'put',
            data: { name: 'Uploader', permissions: ['edit-assets'] },
        });

        await user.keyboard('{Escape}');
        await user.click(card('Uploader').getByRole('button', { name: 'Delete' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete role' }));
        expect(lastVisit(visit)).toEqual({ url: `/settings/roles/${custom.id}`, method: 'delete', data: {} });
    });
});
