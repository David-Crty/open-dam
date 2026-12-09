import { router } from '@inertiajs/react';
import { screen, within } from '@testing-library/react';

import { fakeHttp, lastRequest, settleHttp } from '@tests/fake-http';
import { props, shared } from '@tests/fixtures/Library/Index/default';
import { props as folderProps, shared as viewerShared } from '@tests/fixtures/Library/Index/folder';
import { props as viewerProps } from '@tests/fixtures/Library/Index/viewer';
import { lastVisit, lastVisitOptions, renderPage } from '@tests/render-page';
import LibraryIndex from '@/pages/Library/Index';

const beach = props.assets.data.find((asset) => asset.title === 'Beach sunset')!;
const guidelines = props.assets.data.find((asset) => asset.title === 'Brand guidelines')!;
const internal = props.folders.find((folder) => folder.name === 'Internal')!;

const render = (overrides: Partial<typeof props> = {}) =>
    renderPage(LibraryIndex, { props: { ...props, ...overrides }, shared, url: '/library' });

describe('library', () => {
    it('lists folders and assets, with their type, size, and tags', () => {
        render();

        expect(screen.getByRole('link', { name: 'Campaigns' })).toHaveAttribute(
            'href',
            `/library?folder=${props.folders[0]!.id}`,
        );
        expect(screen.getByRole('link', { name: 'Internal' })).toHaveAttribute(
            'href',
            `/library?folder=${internal.id}`,
        );
        expect(screen.getAllByRole('link', { name: 'Beach sunset' }).at(-1)).toHaveAttribute(
            'href',
            `/assets/${beach.id}`,
        );
        expect(screen.getByText('JPG · 1.0 KB · 640×480')).toBeInTheDocument();
        expect(screen.getByRole('img', { name: 'Beach sunset' })).toHaveAttribute('src', beach.urls.thumbnail!);
        expect(screen.getByText('pdf')).toBeInTheDocument();
        expect(screen.getByRole('button', { name: 'summer' })).toBeInTheDocument();
    });

    it('lets editors upload and create folders, but not viewers', () => {
        const { unmount } = render();
        expect(screen.getByRole('button', { name: 'Upload' })).toBeInTheDocument();
        expect(screen.getByRole('button', { name: 'New folder' })).toBeInTheDocument();
        expect(screen.getAllByRole('checkbox')).toHaveLength(2);
        unmount();

        renderPage(LibraryIndex, { props: viewerProps, shared: viewerShared, url: '/library' });
        expect(screen.queryByRole('button', { name: 'Upload' })).not.toBeInTheDocument();
        expect(screen.queryByRole('button', { name: 'New folder' })).not.toBeInTheDocument();
        expect(screen.queryByRole('checkbox')).not.toBeInTheDocument();
    });

    it('searches titles through the URL, keeping the current folder', async () => {
        const { user, visit } = renderPage(LibraryIndex, { props: folderProps, shared: viewerShared, url: '/library' });

        await user.type(screen.getByPlaceholderText('Search titles and file names'), 'sunset{Enter}');

        expect(lastVisit(visit)).toEqual({
            url: '/library',
            method: 'get',
            data: { q: 'sunset', folder: folderProps.folder!.id },
        });
    });

    it('filters by a tag when one is clicked, and clears the filters', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('button', { name: 'summer' }));
        expect(lastVisit(visit).data).toEqual({ tag: 'summer' });

        visit.mockClear();
        const { user: other } = render({ filters: { q: 'sun', kind: null, tag: 'summer' } });
        expect(screen.getByText('Tag: summer')).toBeInTheDocument();
        await other.click(screen.getByRole('button', { name: 'Clear filters' }));
        expect(lastVisit(visit).data).toEqual({});
    });

    it('shows the breadcrumbs of the open folder', () => {
        renderPage(LibraryIndex, { props: folderProps, shared: viewerShared, url: '/library' });
        const [parent, child] = folderProps.breadcrumbs;
        const breadcrumbs = within(screen.getByRole('navigation', { name: 'breadcrumb' }));

        expect(breadcrumbs.getByRole('link', { name: 'Library' })).toHaveAttribute('href', '/library');
        expect(breadcrumbs.getByRole('link', { name: parent!.name })).toHaveAttribute(
            'href',
            `/library?folder=${parent!.id}`,
        );
        expect(screen.getByRole('heading', { name: child!.name })).toBeInTheDocument();
    });

    it('explains an empty folder, differently when filtering', () => {
        const empty = { ...props.assets, data: [] };

        const { unmount } = render({ assets: empty, folders: [] });
        expect(screen.getByText('This folder is empty')).toBeInTheDocument();
        expect(screen.getByRole('button', { name: 'Choose files' })).toBeInTheDocument();
        unmount();

        render({ assets: empty, filters: { q: 'nothing', kind: null, tag: null } });
        expect(screen.getByText('No assets match these filters')).toBeInTheDocument();
    });

    it('creates a folder inside the current one', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('button', { name: 'New folder' }));
        const dialog = within(screen.getByRole('dialog'));
        await user.type(dialog.getByLabelText('Name'), 'Summer 2026');
        await user.click(dialog.getByRole('button', { name: 'Create folder' }));

        expect(lastVisit(visit)).toEqual({
            url: '/folders',
            method: 'post',
            data: { name: 'Summer 2026', visibility: 'public', parent_id: null },
        });
    });

    it('trashes the selected assets after confirming', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('checkbox', { name: 'Select Beach sunset' }));
        await user.click(screen.getByRole('checkbox', { name: 'Select Brand guidelines' }));
        expect(screen.getByText('2 selected')).toBeInTheDocument();

        await user.click(screen.getByRole('button', { name: 'Trash' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Move to trash' }));

        expect(lastVisit(visit)).toEqual({
            url: '/asset-batch',
            method: 'delete',
            data: { ids: [beach.id, guidelines.id] },
        });
    });

    it('moves the selected assets to the root, and clears the selection', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('checkbox', { name: 'Select Beach sunset' }));
        await user.click(screen.getByRole('button', { name: 'Move' }));
        await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Move' }));

        expect(lastVisit(visit)).toEqual({
            url: '/asset-batch',
            method: 'patch',
            data: { ids: [beach.id], folder_id: null },
        });

        lastVisitOptions(visit).onSuccess?.({} as never);
        expect(await screen.findByRole('checkbox', { name: 'Select Beach sunset' })).not.toBeChecked();
    });

    it('uploads chosen files one request each, then reloads the assets', async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => undefined);
        const request = fakeHttp(() => ({ status: 201, body: { id: 99 } }));
        const { user } = render();
        const input = document.querySelector<HTMLInputElement>('input[type="file"]')!;

        await user.upload(input, new File(['hello'], 'hello.png', { type: 'image/png' }));
        await settleHttp();

        expect(lastRequest(request).url).toBe('/assets');
        expect((lastRequest(request).json as FormData).get('file')).toBeInstanceOf(File);
        expect(screen.getByText('Uploaded 1 of 1')).toBeInTheDocument();
        expect(reload).toHaveBeenCalledWith({ only: ['assets'] });
    });

    it('shows why an upload failed, and refuses files over the limit without sending them', async () => {
        const request = fakeHttp(() => ({
            status: 422,
            body: { errors: { file: ['The file field must be a file.'] } },
        }));
        const { user } = render({ max_upload_mb: 1 });
        const input = document.querySelector<HTMLInputElement>('input[type="file"]')!;

        await user.upload(input, [
            new File(['x'], 'broken.png', { type: 'image/png' }),
            new File([new Uint8Array(2 * 1024 * 1024)], 'huge.png', { type: 'image/png' }),
        ]);
        await settleHttp();

        expect(screen.getByText('The file field must be a file.')).toBeInTheDocument();
        expect(screen.getByText('Larger than 1 MB')).toBeInTheDocument();
        expect(request).toHaveBeenCalledTimes(1);
    });
});
