import { act, screen, within } from '@testing-library/react';

import { fakeHttp, lastRequest, settleHttp } from '@tests/fake-http';
import { props, shared } from '@tests/fixtures/Assets/Show/default';
import { props as documentProps, shared as viewerShared } from '@tests/fixtures/Assets/Show/document';
import { lastVisit, lastVisitOptions, renderPage } from '@tests/render-page';
import AssetShow from '@/pages/Assets/Show';

const { asset } = props;
const preview = (url: string) => ({ body: { url, transformation: 'x' } });

/** Waits out the builder's debounce, then lets the preview request answer. */
async function previewLoaded() {
    await act(() => new Promise((resolve) => setTimeout(resolve, 350)));
    await settleHttp();
}

function render() {
    const request = fakeHttp(() => preview('http://localhost/media/c_limit,w_800,f_auto/beach.jpg'));
    return { request, ...renderPage(AssetShow, { props, shared, url: `/assets/${asset.id}` }) };
}

describe('asset page', () => {
    it('shows the asset with its folder, details, and actions', async () => {
        render();
        await settleHttp();

        expect(screen.getByRole('heading', { name: 'Beach sunset' })).toBeInTheDocument();
        expect(screen.getByText('beach-sunset.jpg · 1.0 KB · 640×480')).toBeInTheDocument();
        const breadcrumbs = within(screen.getByRole('navigation', { name: 'breadcrumb' }));
        expect(breadcrumbs.getByRole('link', { name: 'Campaigns' })).toHaveAttribute(
            'href',
            `/library?folder=${asset.folder_id}`,
        );
        expect(screen.getByRole('img', { name: 'A beach at dusk' })).toHaveAttribute('src', asset.urls.preview!);
        expect(screen.getByLabelText('Title')).toHaveValue('Beach sunset');
        expect(screen.getByLabelText('Alt text')).toHaveValue('A beach at dusk');
        expect(screen.getByText('summer')).toBeInTheDocument();
        expect(screen.getByRole('link', { name: 'Download' })).toHaveAttribute('download', 'beach-sunset.jpg');
    });

    it('saves edited details and new tags', async () => {
        const { user, visit } = render();
        await settleHttp();

        await user.clear(screen.getByLabelText('Title'));
        await user.type(screen.getByLabelText('Title'), 'Hero');
        await user.type(screen.getByLabelText('Tags'), 'Beach{Enter}');
        await user.click(screen.getByRole('button', { name: 'Remove summer' }));
        await user.click(screen.getByRole('button', { name: 'Save changes' }));

        expect(lastVisit(visit)).toEqual({
            url: `/assets/${asset.id}`,
            method: 'patch',
            data: {
                title: 'Hero',
                alt_text: 'A beach at dusk',
                description: '',
                tags: ['beach'],
                folder_id: asset.folder_id,
            },
        });
    });

    it('builds a transformation and shows its signed preview URL', async () => {
        const { user, request } = render();
        await previewLoaded();
        expect(lastRequest(request)).toEqual({
            method: 'post',
            url: `/assets/${asset.id}/urls`,
            json: { transformation: 'c_limit,w_800,f_auto', extension: 'jpg' },
        });
        expect(screen.getByRole('img', { name: 'Transformation preview' })).toHaveAttribute(
            'src',
            'http://localhost/media/c_limit,w_800,f_auto/beach.jpg',
        );

        await user.clear(screen.getByLabelText('Height (px)'));
        await user.type(screen.getByLabelText('Height (px)'), '300');
        await user.click(screen.getByRole('switch', { name: 'Grayscale' }));
        await previewLoaded();

        expect(lastRequest(request).json).toEqual({
            transformation: 'c_limit,w_800,h_300,e_grayscale,f_auto',
            extension: 'jpg',
        });
    });

    it('shows why the server refused a transformation', async () => {
        fakeHttp(() => ({ status: 422, body: { message: 'w_ must be between 1 and 10000.' } }));
        renderPage(AssetShow, { props, shared, url: `/assets/${asset.id}` });
        await previewLoaded();

        expect(screen.getByText('w_ must be between 1 and 10000.')).toBeInTheDocument();
    });

    it('lists the original, preset, and share link URLs', async () => {
        const { user } = render();
        await settleHttp();

        await user.click(screen.getByRole('tab', { name: 'Links' }));

        expect(screen.getByText(asset.urls.original)).toBeInTheDocument();
        expect(
            screen.getByText(asset.urls.original.replace(`/${asset.public_id}.`, `/t_thumbnail/${asset.public_id}.`)),
        ).toBeInTheDocument();
        expect(screen.getByText('For the agency')).toBeInTheDocument();
        expect(screen.getByText(props.shares[0]!.url)).toBeInTheDocument();
    });

    it('shows the EXIF data among the metadata', async () => {
        const { user } = render();
        await settleHttp();

        await user.click(screen.getByRole('tab', { name: 'Metadata' }));

        expect(screen.getByText('Camera model')).toBeInTheDocument();
        expect(screen.getByText('X100V')).toBeInTheDocument();
        expect(screen.getByText(asset.public_id)).toBeInTheDocument();
        expect(screen.getByText('Path').nextElementSibling).toHaveTextContent(props.path);
    });

    it('moves the asset to the trash after confirming', async () => {
        const { user, visit } = render();
        await settleHttp();

        await user.click(screen.getByRole('button', { name: 'Trash' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Move to trash' }));

        expect(lastVisit(visit)).toEqual({ url: `/assets/${asset.id}`, method: 'delete', data: {} });
    });

    it('creates a share link, then shows it to copy', async () => {
        const { user, visit } = render();
        await settleHttp();

        await user.click(screen.getByRole('button', { name: 'Share' }));
        const dialog = within(screen.getByRole('dialog'));
        await user.type(dialog.getByLabelText('Password (optional)'), 'letmein');
        await user.click(dialog.getByRole('button', { name: 'Create link' }));

        expect(lastVisit(visit)).toEqual({
            url: '/share-links',
            method: 'post',
            data: {
                name: 'Beach sunset',
                password: 'letmein',
                expires_on: null,
                allow_download: true,
                asset_id: asset.id,
            },
        });

        await act(async () => {
            lastVisitOptions(visit).onSuccess?.({ flash: { share_url: 'http://localhost/s/abc' } } as never);
        });
        expect(await screen.findByText('http://localhost/s/abc')).toBeInTheDocument();
    });

    it('shows other files without transformations, read-only for viewers', async () => {
        renderPage(AssetShow, { props: documentProps, shared: viewerShared, url: `/assets/${documentProps.asset.id}` });
        await settleHttp();

        expect(screen.queryByRole('tab', { name: 'Transform' })).not.toBeInTheDocument();
        expect(screen.getByText('pdf')).toBeInTheDocument();
        expect(screen.getByLabelText('Title')).toBeDisabled();
        expect(screen.queryByRole('button', { name: 'Save changes' })).not.toBeInTheDocument();
        expect(screen.queryByRole('button', { name: 'Share' })).not.toBeInTheDocument();
        expect(screen.queryByRole('button', { name: 'Trash' })).not.toBeInTheDocument();
    });
});
