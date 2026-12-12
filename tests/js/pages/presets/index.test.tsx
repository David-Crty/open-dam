import { screen, within } from '@testing-library/react';

import { fakeHttp, lastRequest, settleHttp } from '@tests/fake-http';
import { props, shared } from '@tests/fixtures/Presets/Index/default';
import { lastVisit, renderPage } from '@tests/render-page';
import PresetsIndex from '@/pages/Presets/Index';

const thumbnail = props.presets.find((preset) => preset.name === 'thumbnail')!;

async function render() {
    const request = fakeHttp(() => ({ body: { url: 'http://localhost/media/t_thumbnail/sample.jpg' } }));
    const rendered = renderPage(PresetsIndex, { props, shared, url: '/presets' });
    await new Promise((resolve) => setTimeout(resolve, 350));
    await settleHttp();
    return { request, ...rendered };
}

describe('presets', () => {
    it('lists presets with a preview on a sample image', async () => {
        const { request } = await render();

        expect(screen.getByText('t_thumbnail')).toBeInTheDocument();
        expect(screen.getByText('Square thumbnail')).toBeInTheDocument();
        expect(screen.getByText('c_fill,w_300,h_300')).toBeInTheDocument();
        expect(request).toHaveBeenCalledTimes(2);
        expect(lastRequest(request).url).toBe(`/assets/${props.samples[0]!.id}/urls`);
    });

    it('creates a preset', async () => {
        const { user, visit } = await render();

        await user.click(screen.getByRole('button', { name: 'New preset' }));
        const dialog = within(screen.getByRole('dialog'));
        await user.type(dialog.getByLabelText('Name'), 'Card');
        await user.clear(dialog.getByLabelText('Width (px)'));
        await user.type(dialog.getByLabelText('Width (px)'), '600');
        await user.click(dialog.getByRole('button', { name: 'Adjust' }));
        await user.click(dialog.getByRole('switch', { name: 'Grayscale' }));
        expect(dialog.getByText('c_fill,w_600,h_400,e_grayscale')).toBeInTheDocument();
        expect(dialog.queryByRole('button', { name: 'Add preset' })).not.toBeInTheDocument();
        await user.click(dialog.getByRole('button', { name: 'Create preset' }));

        expect(lastVisit(visit)).toEqual({
            url: '/presets',
            method: 'post',
            data: { name: 'card', transformation: 'c_fill,w_600,h_400,e_grayscale', description: '' },
        });
    });

    it('edits and deletes a preset', async () => {
        const { user, visit } = await render();
        const card = () => within(screen.getByText('t_thumbnail').closest('[data-slot="card"]') as HTMLElement);

        await user.click(card().getByRole('button', { name: 'Edit' }));
        const dialog = within(screen.getByRole('dialog'));
        expect(dialog.getByLabelText('Width (px)')).toHaveValue('300');
        await user.click(dialog.getByRole('button', { name: 'Save preset' }));
        expect(lastVisit(visit)).toEqual({
            url: `/presets/${thumbnail.id}`,
            method: 'put',
            data: { name: 'thumbnail', transformation: 'c_fill,w_300,h_300', description: 'Square thumbnail' },
        });

        await user.keyboard('{Escape}');
        await user.click(card().getByRole('button', { name: 'Delete' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete preset' }));
        expect(lastVisit(visit)).toEqual({ url: `/presets/${thumbnail.id}`, method: 'delete', data: {} });
    });
});
