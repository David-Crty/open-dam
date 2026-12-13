import { router } from '@inertiajs/react';
import { fireEvent, screen, waitFor, within } from '@testing-library/react';

import { fakeHttp, lastRequest, sentRequests, settleHttp, debounceElapsed } from '@tests/fake-http';
import { props, shared } from '@tests/fixtures/Library/Index/default';
import { props as folderProps, shared as viewerShared } from '@tests/fixtures/Library/Index/folder';
import { props as viewerProps } from '@tests/fixtures/Library/Index/viewer';
import { lastVisit, lastVisitOptions, renderPage } from '@tests/render-page';
import LibraryIndex from '@/pages/Library/Index';

const beach = props.assets.data.find((asset) => asset.title === 'Beach sunset')!;
const guidelines = props.assets.data.find((asset) => asset.title === 'Brand guidelines')!;
const internal = props.folders.find((folder) => folder.name === 'Internal')!;

const card = (title: string) =>
    screen.getByRole('checkbox', { name: `Select ${title}` }).closest<HTMLElement>('[draggable="true"]')!;

/** jsdom has no DataTransfer; this one keeps what the drag source sets, as a browser does. */
function dataTransfer(files: File[] = [], entries: object[] = files.map(fileEntry)) {
    const data = new Map<string, string>(entries.length ? [['Files', '']] : []);
    return {
        get types() {
            return [...data.keys()];
        },
        files,
        items: entries.map((entry) => ({ webkitGetAsEntry: () => entry })),
        effectAllowed: 'none',
        dropEffect: 'none',
        setData: (type: string, value: string) => data.set(type, value),
        getData: (type: string) => data.get(type) ?? '',
        setDragImage: vi.fn(),
    };
}

function fileEntry(file: File) {
    return {
        name: file.name,
        isFile: true,
        isDirectory: false,
        file: (resolve: (file: File) => void) => resolve(file),
    };
}

/** A directory that lists its entries in one batch, then an empty one, as browsers do. */
function directoryEntry(name: string, entries: object[]) {
    return {
        name,
        isFile: false,
        isDirectory: true,
        createReader: () => {
            let batches = [entries, []];
            return {
                readEntries: (resolve: (batch: object[]) => void) => {
                    const [batch = [], ...rest] = batches;
                    batches = rest;
                    resolve(batch);
                },
            };
        },
    };
}

function drag(source: HTMLElement, target: HTMLElement, transfer = dataTransfer()) {
    fireEvent.dragStart(source, { dataTransfer: transfer });
    fireEvent.dragOver(target, { dataTransfer: transfer });
    fireEvent.drop(target, { dataTransfer: transfer });
    fireEvent.dragEnd(source, { dataTransfer: transfer });
    return transfer;
}

const render = (overrides: Partial<typeof props> = {}) =>
    renderPage(LibraryIndex, { props: { ...props, ...overrides }, shared, url: '/library' });

describe('library', () => {
    it('lists folders and assets, with their type, size, and tags', () => {
        render();

        expect(screen.getByRole('link', { name: 'Campaigns' })).toHaveAttribute(
            'href',
            `/library?folder=${props.folders[0]!.id}`,
        );
        expect(screen.getByRole('link', { name: /^Internal/ })).toHaveAttribute(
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

    it('lets editors upload, create folders, and select, drag, or manage folders, but not viewers', () => {
        const { unmount } = render();
        expect(screen.getByRole('button', { name: 'Upload' })).toBeInTheDocument();
        expect(screen.getByRole('button', { name: 'New folder' })).toBeInTheDocument();
        expect(screen.getAllByRole('checkbox')).toHaveLength(2);
        unmount();

        renderPage(LibraryIndex, { props: viewerProps, shared: viewerShared, url: '/library' });
        expect(screen.queryByRole('button', { name: 'Upload' })).not.toBeInTheDocument();
        expect(screen.queryByRole('button', { name: 'New folder' })).not.toBeInTheDocument();
        expect(screen.queryByRole('checkbox')).not.toBeInTheDocument();
        expect(document.querySelector('[draggable="true"]')).toBeNull();
        expect(screen.queryByRole('button', { name: /More actions for folder/ })).not.toBeInTheDocument();
    });

    it('searches titles once typing pauses, keeping the current folder', async () => {
        const { user, visit } = renderPage(LibraryIndex, { props: folderProps, shared: viewerShared, url: '/library' });

        await user.type(screen.getByLabelText('Search the library'), 'sunset');

        await debounceElapsed();
        expect(lastVisit(visit)).toEqual({
            url: '/library',
            method: 'get',
            data: { q: 'sunset', folder: folderProps.folder!.id },
        });
        expect(visit).toHaveBeenCalledTimes(1);
    });

    it('filters by a tag when one is clicked, and clears the filters', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('button', { name: 'summer' }));
        expect(lastVisit(visit).data).toEqual({ tag: 'summer' });

        visit.mockClear();
        const { user: other } = render({ filters: { ...props.filters, q: 'sun', tag: 'summer' } });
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

        render({ assets: empty, filters: { ...props.filters, q: 'nothing' } });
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
        const flushAll = vi.spyOn(router, 'flushAll');
        const request = fakeHttp(() => ({ status: 201, body: { id: 99 } }));
        const { user } = render();
        const input = document.querySelector<HTMLInputElement>('input[type="file"]')!;

        await user.upload(input, new File(['hello'], 'hello.png', { type: 'image/png' }));
        await settleHttp();

        expect(lastRequest(request).url).toBe('/assets');
        expect((lastRequest(request).json as FormData).get('file')).toBeInstanceOf(File);
        expect(screen.getByText('Uploaded 1 of 1')).toBeInTheDocument();
        expect(reload).toHaveBeenCalledWith({ only: ['assets', 'folders', 'tree', 'people'] });
        expect(flushAll).toHaveBeenCalled();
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

    it('drags the selected assets onto a folder to move them all there', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('checkbox', { name: 'Select Beach sunset' }));
        await user.click(screen.getByRole('checkbox', { name: 'Select Brand guidelines' }));
        drag(card('Beach sunset'), screen.getByRole('link', { name: /^Internal/ }));

        expect(lastVisit(visit)).toEqual({
            url: '/asset-batch',
            method: 'patch',
            data: { ids: [beach.id, guidelines.id], folder_id: internal.id },
        });

        lastVisitOptions(visit).onSuccess?.({} as never);
        expect(await screen.findByRole('checkbox', { name: 'Select Beach sunset' })).not.toBeChecked();
    });

    it('drags an asset that is not selected on its own', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('checkbox', { name: 'Select Beach sunset' }));
        drag(card('Brand guidelines'), screen.getByRole('link', { name: /^Internal/ }));

        expect(lastVisit(visit).data).toEqual({ ids: [guidelines.id], folder_id: internal.id });
    });

    it('drags an asset up to a parent folder or the library root through the breadcrumbs', () => {
        const [parent] = folderProps.breadcrumbs;
        const [asset] = folderProps.assets.data;
        const { visit } = renderPage(LibraryIndex, { props: folderProps, shared, url: '/library' });
        const breadcrumbs = within(screen.getByRole('navigation', { name: 'breadcrumb' }));

        drag(card(asset!.title), breadcrumbs.getByRole('link', { name: parent!.name }));
        expect(lastVisit(visit).data).toEqual({ ids: [asset!.id], folder_id: parent!.id });

        drag(card(asset!.title), breadcrumbs.getByRole('link', { name: 'Library' }));
        expect(lastVisit(visit).data).toEqual({ ids: [asset!.id], folder_id: null });
    });

    it('neither moves nor uploads an asset dropped back on its own folder', () => {
        const request = fakeHttp(() => ({ status: 201, body: { id: 99 } }));
        const { visit } = render();

        const thumbnail = new File(['jpg'], 'thumbnail.jpg', { type: 'image/jpeg' });
        drag(card('Beach sunset'), screen.getByRole('heading', { name: 'Library' }), dataTransfer([thumbnail]));

        expect(visit).not.toHaveBeenCalled();
        expect(request).not.toHaveBeenCalled();
        expect(screen.queryByText(/Uploaded/)).not.toBeInTheDocument();
    });

    it('uploads files dropped from the computer', async () => {
        const request = fakeHttp(() => ({ status: 201, body: { id: 99 } }));
        render();
        const file = new File(['hello'], 'hello.png', { type: 'image/png' });

        fireEvent.drop(screen.getByRole('heading', { name: 'Library' }), { dataTransfer: dataTransfer([file]) });
        await settleHttp();

        expect(lastRequest(request).url).toBe('/assets');
    });

    it('turns a dropped directory into folders and uploads each file into its own', async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => undefined);
        const request = fakeHttp((config) =>
            config.url === '/folder-paths'
                ? { body: { Shoot: 10, 'Shoot/Raw': 11 } }
                : { status: 201, body: { id: 99 } },
        );
        render();
        const file = (name: string) => new File(['x'], name, { type: 'image/png' });
        const tree = [
            directoryEntry('Shoot', [
                fileEntry(file('cover.png')),
                fileEntry(file('.DS_Store')),
                directoryEntry('Raw', [fileEntry(file('take-1.png'))]),
            ]),
            fileEntry(file('loose.png')),
        ];

        fireEvent.drop(screen.getByRole('heading', { name: 'Library' }), { dataTransfer: dataTransfer([], tree) });
        await waitFor(() => expect(request).toHaveBeenCalledTimes(4));
        await settleHttp();

        const [layout, ...uploads] = sentRequests(request);
        expect(layout).toEqual({
            method: 'post',
            url: '/folder-paths',
            json: { parent_id: null, paths: ['Shoot', 'Shoot/Raw'] },
        });
        const destinations = Object.fromEntries(
            uploads.map(({ json }) => [
                ((json as FormData).get('file') as File).name,
                (json as FormData).get('folder_id'),
            ]),
        );
        expect(destinations).toEqual({ 'cover.png': '10', 'take-1.png': '11', 'loose.png': null });
        expect(reload).toHaveBeenCalledWith({ only: ['folders', 'tree'] });
    });

    it('uploads a chosen directory into folders from the menu beside Upload', async () => {
        const request = fakeHttp((config) =>
            config.url === '/folder-paths'
                ? { body: { Shoot: 10, 'Shoot/Raw': 11 } }
                : { status: 201, body: { id: 99 } },
        );
        const { user } = render();
        const chosen = ['Shoot/cover.png', 'Shoot/.DS_Store', 'Shoot/Raw/take-1.png'].map((path) => {
            const file = new File(['x'], path.split('/').at(-1)!, { type: 'image/png' });
            Object.defineProperty(file, 'webkitRelativePath', { value: path });
            return file;
        });

        await user.click(screen.getByRole('button', { name: 'More ways to upload' }));
        expect(screen.getByRole('menuitem', { name: 'Files' })).toBeInTheDocument();
        await user.click(screen.getByRole('menuitem', { name: 'Folder' }));
        await user.upload(document.querySelectorAll<HTMLInputElement>('input[type="file"]')[1]!, chosen);
        await waitFor(() => expect(request).toHaveBeenCalledTimes(3));
        await settleHttp();

        const [layout, ...uploads] = sentRequests(request);
        expect(layout!.json).toEqual({ parent_id: null, paths: ['Shoot', 'Shoot/Raw'] });
        expect(uploads.map(({ json }) => (json as FormData).get('folder_id'))).toEqual(['10', '11']);
    });

    it('says why a dropped directory could not become a folder', async () => {
        fakeHttp(() => ({ status: 403, body: { message: 'This action is unauthorized.' } }));
        render();

        fireEvent.drop(screen.getByRole('heading', { name: 'Library' }), {
            dataTransfer: dataTransfer([], [directoryEntry('Shoot', [])]),
        });

        expect(await screen.findByText('This action is unauthorized.')).toBeInTheDocument();
        expect(screen.queryByText(/Uploaded/)).not.toBeInTheDocument();
    });

    it('opens the current folder actions from its name, but only for folder managers', async () => {
        const [, child] = folderProps.breadcrumbs;
        const { user, unmount } = renderPage(LibraryIndex, { props: folderProps, shared, url: '/library' });

        await user.click(screen.getByRole('button', { name: `${child!.name} actions` }));
        expect(screen.getByRole('menuitem', { name: 'Edit folder' })).toBeInTheDocument();
        await user.click(screen.getByRole('menuitem', { name: 'Delete folder' }));
        expect(
            within(screen.getByRole('alertdialog')).getByText(
                'The asset inside will be deleted as well; you can restore it from the trash until it is emptied.',
            ),
        ).toBeInTheDocument();
        unmount();

        renderPage(LibraryIndex, { props: folderProps, shared: viewerShared, url: '/library' });
        expect(screen.getByRole('heading', { name: child!.name })).toBeInTheDocument();
        expect(screen.queryByRole('button', { name: `${child!.name} actions` })).not.toBeInTheDocument();
    });

    it('folds the middle of a deep path into a menu', async () => {
        const path = ['One', 'Two', 'Three', 'Four'].map((name, index) => ({
            ...folderProps.folder!,
            id: 100 + index,
            name,
        }));
        const { user } = renderPage(LibraryIndex, {
            props: { ...folderProps, folder: path.at(-1)!, breadcrumbs: path },
            shared: viewerShared,
            url: '/library',
        });
        const breadcrumbs = within(screen.getByRole('navigation', { name: 'breadcrumb' }));

        expect(breadcrumbs.getByRole('link', { name: 'Three' })).toBeInTheDocument();
        expect(breadcrumbs.queryByRole('link', { name: 'One' })).not.toBeInTheDocument();

        await user.click(breadcrumbs.getByRole('button', { name: 'Show hidden folders' }));
        expect(screen.getByRole('menuitem', { name: 'One' })).toHaveAttribute('href', '/library?folder=100');
        expect(screen.getByRole('menuitem', { name: 'Two' })).toBeInTheDocument();
    });

    it('switches to a list showing who uploaded each asset and when it changed, and remembers it', async () => {
        const [person] = props.people;
        const { user, unmount } = render();

        expect(screen.getByRole('radio', { name: 'Grid' })).toBeChecked();
        await user.click(screen.getByRole('radio', { name: 'List' }));

        const beachRow = within(screen.getByRole('link', { name: 'Beach sunset' }).closest('tr')!);
        expect(beachRow.getByText(person!.name)).toBeInTheDocument();
        expect(beachRow.getByRole('button', { name: 'More actions for Beach sunset' })).toBeInTheDocument();
        expect(screen.getByRole('columnheader', { name: 'Modified' })).toBeInTheDocument();
        expect(screen.getByRole('link', { name: /^Internal/ }).closest('tr')).toHaveTextContent('Folder');
        unmount();

        render();
        expect(screen.getByRole('radio', { name: 'List' })).toBeChecked();
        expect(screen.getByRole('table')).toBeInTheDocument();
    });

    it('selects every asset of the page from the list header, and drags them onto a folder row', async () => {
        localStorage.setItem('library-view', 'list');
        const { user, visit } = render();

        await user.click(screen.getByRole('checkbox', { name: 'Select all' }));
        expect(screen.getByText('2 selected')).toBeInTheDocument();

        const folderRow = screen.getByRole('link', { name: /^Internal/ }).closest('tr')!;
        drag(card('Brand guidelines'), folderRow);
        expect(lastVisit(visit).data).toEqual({
            ids: props.assets.data.map((asset) => asset.id),
            folder_id: internal.id,
        });

        await user.click(screen.getByRole('checkbox', { name: 'Select all' }));
        expect(screen.queryByText(/selected$/)).not.toBeInTheDocument();
    });

    it('shows subfolders without calling the folder empty when it has no assets', () => {
        render({ assets: { ...props.assets, data: [] } });

        expect(screen.getByRole('link', { name: /^Internal/ })).toBeInTheDocument();
        expect(screen.queryByText('This folder is empty')).not.toBeInTheDocument();
    });

    it('filters by type, uploader, and modification date from Drive-like chips', async () => {
        const [person] = props.people;
        const { user, visit } = render();

        await user.click(screen.getByRole('button', { name: 'Type' }));
        await user.click(screen.getByRole('menuitemradio', { name: 'Images' }));
        expect(lastVisit(visit).data).toEqual({ kind: 'image' });

        await user.click(screen.getByRole('button', { name: 'People' }));
        await user.click(screen.getByRole('menuitemradio', { name: new RegExp(person!.name) }));
        expect(lastVisit(visit).data).toEqual({ uploader: person!.id });

        await user.click(screen.getByRole('button', { name: 'Modified' }));
        await user.click(screen.getByRole('menuitemradio', { name: 'Last 7 days' }));
        expect(lastVisit(visit).data).toEqual({ modified: 'past_week' });
    });

    it('shows the chosen filters on their chips, each cleared on its own', async () => {
        const [person] = props.people;
        const { user, visit } = render({ filters: { ...props.filters, uploader: person!.id, modified: 'today' } });

        expect(screen.getByRole('button', { name: `People: ${person!.name}` })).toBeInTheDocument();
        expect(screen.getByRole('button', { name: 'Modified: Today' })).toBeInTheDocument();

        await user.click(screen.getByRole('button', { name: 'Clear modified filter' }));
        expect(lastVisit(visit).data).toEqual({ uploader: person!.id });
    });

    it('opens, downloads, and copies the link of an asset from its menu', async () => {
        const { user } = render();

        await user.click(screen.getByRole('button', { name: 'More actions for Beach sunset' }));
        expect(screen.getByRole('menuitem', { name: 'Open' })).toHaveAttribute('href', `/assets/${beach.id}`);
        expect(screen.getByRole('menuitem', { name: 'Download' })).toHaveAttribute('href', beach.urls.original);
        await user.click(screen.getByRole('menuitem', { name: 'Copy link' }));
        expect(await navigator.clipboard.readText()).toBe(beach.urls.original);
    });

    it('moves or trashes just that asset from its menu', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('button', { name: 'More actions for Brand guidelines' }));
        await user.click(screen.getByRole('menuitem', { name: 'Move' }));
        await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Move' }));
        expect(lastVisit(visit).data).toEqual({ ids: [guidelines.id], folder_id: null });
        expect(screen.queryByRole('menu')).not.toBeInTheDocument();

        await user.click(screen.getByRole('button', { name: 'More actions for Beach sunset' }));
        await user.click(screen.getByRole('menuitem', { name: 'Move to trash' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Move to trash' }));
        expect(lastVisit(visit)).toEqual({ url: '/asset-batch', method: 'delete', data: { ids: [beach.id] } });
    });

    it('renames an asset from its menu', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('button', { name: 'More actions for Beach sunset' }));
        await user.click(screen.getByRole('menuitem', { name: 'Rename' }));
        const dialog = within(screen.getByRole('dialog'));
        await user.clear(dialog.getByLabelText('Title'));
        await user.type(dialog.getByLabelText('Title'), 'Golden hour');
        await user.click(dialog.getByRole('button', { name: 'Rename' }));

        expect(lastVisit(visit)).toEqual({
            url: `/assets/${beach.id}`,
            method: 'patch',
            data: { title: 'Golden hour' },
        });
    });

    it('leaves viewers only the actions that change nothing', async () => {
        const { user } = renderPage(LibraryIndex, { props: viewerProps, shared: viewerShared, url: '/library' });
        const [asset] = viewerProps.assets.data;

        await user.click(screen.getByRole('button', { name: `More actions for ${asset!.title}` }));

        expect(screen.getAllByRole('menuitem').map((item) => item.textContent?.trim())).toEqual([
            'Open',
            'Download',
            'Copy link',
        ]);
    });

    it('deletes a folder from its menu, saying the folder is empty', async () => {
        const { user, visit } = render();

        await user.click(screen.getByRole('button', { name: 'More actions for folder Internal' }));
        expect(screen.getByRole('menuitem', { name: 'Open' })).toHaveAttribute(
            'href',
            `/library?folder=${internal.id}`,
        );
        await user.click(screen.getByRole('menuitem', { name: 'Delete folder' }));

        const dialog = within(screen.getByRole('alertdialog'));
        expect(dialog.getByText('The folder is empty, so nothing else is deleted.')).toBeInTheDocument();
        await user.click(dialog.getByRole('button', { name: 'Delete folder' }));
        expect(lastVisit(visit)).toEqual({ url: `/folders/${internal.id}`, method: 'delete', data: {} });
    });
});
