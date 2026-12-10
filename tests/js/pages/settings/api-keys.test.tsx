import { screen, within } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Settings/ApiKeys/default';
import { lastVisit, renderPage } from '@tests/render-page';
import ApiKeys from '@/pages/Settings/ApiKeys';

const key = props.keys[0]!;
const render = (overrides = {}, flash = {}) =>
    renderPage(ApiKeys, { props: { ...props, ...overrides }, shared, url: '/settings/api-keys', flash });

describe('API keys', () => {
    it('lists keys by their prefix and access', () => {
        const scoped = { ...key, id: key.id + 1, name: 'Uploads', scopes: ['view-assets' as const] };
        render({ keys: [key, scoped] });

        expect(screen.getByText('CI')).toBeInTheDocument();
        expect(screen.getAllByText(`${key.prefix}…`)).toHaveLength(2);
        expect(screen.getAllByText('Never')).toHaveLength(2);
        expect(within(screen.getByText('CI').closest('tr')!).getByText('Full access')).toBeInTheDocument();
        expect(within(screen.getByText('Uploads').closest('tr')!).getByText('View assets')).toBeInTheDocument();
    });

    it('shows a new key once, from the flash', () => {
        render({}, { api_key: 'odam_secret' });

        expect(screen.getByText('Copy your new key now')).toBeInTheDocument();
        expect(screen.getByText('odam_secret')).toBeInTheDocument();
    });

    it('creates full access keys and revokes keys', async () => {
        const { user, visit } = render();

        await user.type(screen.getByPlaceholderText('What is this key for?'), 'Website');
        await user.click(screen.getByRole('button', { name: 'Create key' }));
        expect(lastVisit(visit)).toEqual({
            url: '/settings/api-keys',
            method: 'post',
            data: { name: 'Website', full_access: true },
        });

        await user.click(screen.getByRole('button', { name: 'Revoke' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Revoke key' }));
        expect(lastVisit(visit)).toEqual({ url: `/settings/api-keys/${key.id}`, method: 'delete', data: {} });
    });

    it('scopes keys to permissions the user has', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('switch', { name: /Full access/ }));
        expect(screen.getByRole('checkbox', { name: 'Upload assets' })).toBeDisabled();
        await user.click(screen.getByRole('checkbox', { name: 'View assets' }));
        await user.type(screen.getByPlaceholderText('What is this key for?'), 'Read only');
        await user.click(screen.getByRole('button', { name: 'Create key' }));

        expect(lastVisit(visit)).toEqual({
            url: '/settings/api-keys',
            method: 'post',
            data: { name: 'Read only', full_access: false, scopes: ['view-assets'] },
        });
    });
});
