import { screen, within } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Settings/ApiKeys/default';
import { lastVisit, renderPage } from '@tests/render-page';
import ApiKeys from '@/pages/Settings/ApiKeys';

const key = props.keys[0]!;

describe('API keys', () => {
    it('lists keys by their prefix only', () => {
        renderPage(ApiKeys, { props, shared, url: '/settings/api-keys' });

        expect(screen.getByText('CI')).toBeInTheDocument();
        expect(screen.getByText(`${key.prefix}…`)).toBeInTheDocument();
        expect(screen.getByText('Never')).toBeInTheDocument();
    });

    it('shows a new key once, from the flash', () => {
        renderPage(ApiKeys, { props, shared, url: '/settings/api-keys', flash: { api_key: 'odam_secret' } });

        expect(screen.getByText('Copy your new key now')).toBeInTheDocument();
        expect(screen.getByText('odam_secret')).toBeInTheDocument();
    });

    it('creates and revokes keys', async () => {
        const { user, visit } = renderPage(ApiKeys, { props, shared, url: '/settings/api-keys' });

        await user.type(screen.getByPlaceholderText('What is this key for?'), 'Website');
        await user.click(screen.getByRole('button', { name: 'Create key' }));
        expect(lastVisit(visit)).toEqual({ url: '/settings/api-keys', method: 'post', data: { name: 'Website' } });

        await user.click(screen.getByRole('button', { name: 'Revoke' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Revoke key' }));
        expect(lastVisit(visit)).toEqual({ url: `/settings/api-keys/${key.id}`, method: 'delete', data: {} });
    });
});
