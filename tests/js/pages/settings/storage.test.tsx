import { screen, within } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Settings/Storage/default';
import { lastVisit, renderPage } from '@tests/render-page';
import Storage from '@/pages/Settings/Storage';

const card = (name: string) => within(screen.getByText(name).closest('[data-slot="card"]') as HTMLElement);
const archive = props.locations.find((location) => location.name === 'Archive bucket')!;

describe('storage', () => {
    it('describes each location, and only offers to delete unused ones', () => {
        renderPage(Storage, { props, shared, url: '/settings/storage-locations' });

        expect(card('Local storage').getByText('1 asset')).toBeInTheDocument();
        expect(card('Local storage').queryByRole('button', { name: 'Delete' })).not.toBeInTheDocument();
        expect(card('Archive bucket').getByText('S3 · archive · eu-west-1')).toBeInTheDocument();
        expect(card('Archive bucket').getByRole('button', { name: 'Delete' })).toBeInTheDocument();
    });

    it('adds an S3 location', async () => {
        const { user, visit } = renderPage(Storage, { props, shared, url: '/settings/storage-locations' });

        await user.click(screen.getByRole('button', { name: 'Add location' }));
        const dialog = within(screen.getByRole('dialog'));
        await user.type(dialog.getByLabelText('Name'), 'R2');
        await user.type(dialog.getByLabelText('Bucket'), 'assets');
        await user.type(dialog.getByLabelText('Endpoint (optional)'), 'https://example.r2.cloudflarestorage.com');
        await user.type(dialog.getByLabelText('Access key ID'), 'key');
        await user.type(dialog.getByLabelText('Secret access key'), 'secret');
        await user.click(dialog.getByRole('switch', { name: 'Use for new uploads' }));
        await user.click(dialog.getByRole('button', { name: 'Save' }));

        expect(lastVisit(visit)).toEqual({
            url: '/settings/storage-locations',
            method: 'post',
            data: {
                name: 'R2',
                driver: 's3',
                root: 'storage/app/assets',
                bucket: 'assets',
                region: 'us-east-1',
                endpoint: 'https://example.r2.cloudflarestorage.com',
                path_style: false,
                access_key_id: 'key',
                secret_access_key: 'secret',
                is_default: true,
            },
        });
    });

    it('edits a location without resending its secret', async () => {
        const { user, visit } = renderPage(Storage, { props, shared, url: '/settings/storage-locations' });

        await user.click(card('Archive bucket').getByRole('button', { name: 'Edit' }));
        const dialog = within(screen.getByRole('dialog'));
        expect(dialog.getByLabelText('Access key ID')).toHaveValue('AKIAEXAMPLE');
        expect(dialog.getByLabelText('Secret access key')).toHaveValue('');
        await user.click(dialog.getByRole('button', { name: 'Save' }));

        expect(lastVisit(visit)).toEqual(
            expect.objectContaining({ url: `/settings/storage-locations/${archive.id}`, method: 'put' }),
        );
        expect(lastVisit(visit).data.secret_access_key).toBe('');
    });

    it('shows why a location could not be deleted', () => {
        renderPage(Storage, {
            props,
            shared,
            url: '/settings/storage-locations',
            errors: { location: 'This location still holds assets.' },
        });

        expect(screen.getByText('This location still holds assets.')).toBeInTheDocument();
    });
});
