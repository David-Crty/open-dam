import { screen, within } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Trash/Index/default';
import { lastVisit, renderPage } from '@tests/render-page';
import TrashIndex from '@/pages/Trash/Index';

const banner = props.assets.data.find((asset) => asset.title === 'Old banner')!;
const render = (overrides: Partial<typeof props> = {}) =>
    renderPage(TrashIndex, { props: { ...props, ...overrides }, shared, url: '/trash' });

describe('trash', () => {
    it('lists trashed assets with how long they are kept', () => {
        render();

        expect(screen.getByText('Old banner')).toBeInTheDocument();
        expect(screen.getByText(/old-banner\.jpg/)).toBeInTheDocument();
        expect(screen.getByText(/deleted for good after 30 days/)).toBeInTheDocument();
    });

    it('restores an asset', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('button', { name: 'Restore' }));

        expect(lastVisit(visit)).toEqual({ url: `/trash/${banner.id}/restore`, method: 'post', data: {} });
    });

    it('deletes an asset forever after confirming', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('button', { name: 'Delete forever' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete forever' }));

        expect(lastVisit(visit)).toEqual({ url: `/trash/${banner.id}`, method: 'delete', data: {} });
    });

    it('says when the trash is empty', () => {
        render({ assets: { ...props.assets, data: [] } });

        expect(screen.getByText('The trash is empty')).toBeInTheDocument();
    });
});
