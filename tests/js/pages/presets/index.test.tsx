import { screen, within } from '@testing-library/react';

import { fakeHttp, lastRequest, debounceElapsed } from '@tests/fake-http';
import { props, shared } from '@tests/fixtures/Presets/Index/default';
import { lastVisit, renderPage } from '@tests/render-page';
import PresetsIndex from '@/pages/Presets/Index';

const thumbnail = props.presets.data.find((preset) => preset.name === 'thumbnail')!;

async function render() {
    const request = fakeHttp(() => ({ body: { url: 'http://localhost/media/t_thumbnail/sample.jpg' } }));
    const rendered = renderPage(PresetsIndex, { props, shared, url: '/presets' });
    await debounceElapsed();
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
        expect(screen.getByText('1–2 of 2')).toBeInTheDocument();
    });

    it('previews presets on the sample image of choice, and opens one from its preview', async () => {
        const { user, request } = await render();
        const other = props.samples[1]!;

        await user.click(screen.getByRole('combobox', { name: 'Preview on' }));
        await user.click(screen.getByRole('option', { name: other.title }));
        await debounceElapsed();
        expect(lastRequest(request).url).toBe(`/assets/${other.id}/urls`);

        await user.click(screen.getByRole('button', { name: 'Edit t_thumbnail' }));
        const dialog = within(screen.getByRole('dialog'));
        expect(dialog.getByText(`${other.public_id}.${other.extension}`, { exact: false })).toBeInTheDocument();
        expect(dialog.getByRole('button', { name: `Preview on ${other.title}` })).toHaveAttribute(
            'aria-pressed',
            'true',
        );
    });

    it('searches presets once typing pauses', async () => {
        const { user, visit } = await render();

        await user.type(screen.getByLabelText('Search presets'), 'thumb');

        await debounceElapsed();
        expect(lastVisit(visit)).toEqual({ url: '/presets', method: 'get', data: { q: 'thumb' } });
        expect(visit).toHaveBeenCalledTimes(1);
    });

    it('says when no preset matches the search, and clears it', async () => {
        const { user, visit } = renderPage(PresetsIndex, {
            props: { ...props, presets: { ...props.presets, data: [], total: 0 }, filters: { q: 'nothing' } },
            shared,
            url: '/presets?q=nothing',
        });

        expect(screen.getByText('No preset matches “nothing”.')).toBeInTheDocument();
        expect(screen.getByLabelText('Search presets')).toHaveValue('nothing');
        await debounceElapsed();
        expect(visit).not.toHaveBeenCalled();

        await user.clear(screen.getByLabelText('Search presets'));
        await debounceElapsed();
        expect(lastVisit(visit)).toEqual({ url: '/presets', method: 'get', data: {} });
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
        await user.click(screen.getByRole('button', { name: 'More actions for t_thumbnail' }));
        await user.click(screen.getByRole('menuitem', { name: 'Edit' }));
        const dialog = within(screen.getByRole('dialog'));
        expect(dialog.getByLabelText('Width (px)')).toHaveValue('300');
        await user.click(dialog.getByRole('button', { name: 'Save preset' }));
        expect(lastVisit(visit)).toEqual({
            url: `/presets/${thumbnail.id}`,
            method: 'put',
            data: { name: 'thumbnail', transformation: 'c_fill,w_300,h_300', description: 'Square thumbnail' },
        });

        await user.keyboard('{Escape}');
        await user.click(screen.getByRole('button', { name: 'More actions for t_thumbnail' }));
        await user.click(screen.getByRole('menuitem', { name: 'Delete' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Delete preset' }));
        expect(lastVisit(visit)).toEqual({ url: `/presets/${thumbnail.id}`, method: 'delete', data: {} });
    });
});
