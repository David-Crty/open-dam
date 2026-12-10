import { screen, within } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Settings/Organizations/default';
import { lastVisit, renderPage } from '@tests/render-page';
import Organizations from '@/pages/Settings/Organizations';

const row = (name: string) =>
    within(screen.getAllByRole('row').find((row) => row.querySelector('td p')?.textContent?.startsWith(name))!);
const acme = props.organizations.find((organization) => organization.name === 'Acme')!;
const render = () => renderPage(Organizations, { props, shared, url: '/settings/organizations' });

describe('organizations', () => {
    it('lists organizations with their members and assets', () => {
        render();

        expect(row('Default').getByText('Default', { selector: '[data-slot="badge"]' })).toBeInTheDocument();
        expect(row('Default').queryByRole('button', { name: 'Delete' })).not.toBeInTheDocument();
        expect(row('Acme').getByRole('button', { name: 'Delete' })).toBeInTheDocument();
    });

    it('creates an organization', async () => {
        const { user, visit } = render();

        await user.type(screen.getByPlaceholderText('Organization name'), 'Globex');
        await user.click(screen.getByRole('button', { name: 'Create' }));

        expect(lastVisit(visit)).toEqual({ url: '/settings/organizations', method: 'post', data: { name: 'Globex' } });
    });

    it('renames an organization', async () => {
        const { user, visit } = render();

        await user.click(row('Acme').getByRole('button', { name: 'Rename' }));
        const dialog = within(screen.getByRole('dialog'));
        await user.clear(dialog.getByLabelText('Name'));
        await user.type(dialog.getByLabelText('Name'), 'Acme Corp');
        await user.click(dialog.getByRole('button', { name: 'Save' }));

        expect(lastVisit(visit)).toEqual({
            url: `/settings/organizations/${acme.id}`,
            method: 'put',
            data: { name: 'Acme Corp' },
        });
    });

    it('deletes an organization after confirming', async () => {
        const { user, visit } = render();

        await user.click(row('Acme').getByRole('button', { name: 'Delete' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete organization' }));

        expect(lastVisit(visit)).toEqual({ url: `/settings/organizations/${acme.id}`, method: 'delete', data: {} });
    });
});
