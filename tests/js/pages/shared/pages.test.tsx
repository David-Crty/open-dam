import { screen, within } from '@testing-library/react';

import { props as folderProps, shared as folderShared } from '@tests/fixtures/Shared/Folder/default';
import { props as showProps, shared as showShared } from '@tests/fixtures/Shared/Show/default';
import { props as unlockProps, shared as unlockShared } from '@tests/fixtures/Shared/Unlock/default';
import { lastVisit, renderPage } from '@tests/render-page';
import SharedFolder from '@/pages/Shared/Folder';
import SharedShow from '@/pages/Shared/Show';
import SharedUnlock from '@/pages/Shared/Unlock';

describe('shared asset', () => {
    it('shows the asset and its description, with a download link', () => {
        renderPage(SharedShow, { props: showProps, shared: showShared, url: `/s/${showProps.share.token}` });

        expect(screen.getByRole('heading', { name: 'Beach sunset' })).toBeInTheDocument();
        expect(screen.getByText('Taken in Biarritz.')).toBeInTheDocument();
        expect(screen.getByRole('link', { name: 'Download original' })).toHaveAttribute(
            'href',
            `/s/${showProps.share.token}/assets/${showProps.asset.id}/download`,
        );
    });

    it('hides the download link when the link forbids it', () => {
        renderPage(SharedShow, {
            props: { ...showProps, share: { ...showProps.share, allow_download: false } },
            shared: showShared,
        });

        expect(screen.queryByRole('link', { name: 'Download original' })).not.toBeInTheDocument();
    });
});

describe('shared folder', () => {
    it('browses subfolders and previews an asset', async () => {
        const { user } = renderPage(SharedFolder, { props: folderProps, shared: folderShared });
        const base = `/s/${folderProps.share.token}`;

        expect(screen.getByRole('link', { name: 'Press kit' })).toHaveAttribute('href', base);
        expect(screen.getByText('Logos', { selector: 'span' })).toBeInTheDocument();

        await user.click(screen.getByRole('button', { name: /Logo dark/ }));
        const dialog = within(screen.getByRole('dialog'));
        expect(dialog.getByRole('heading', { name: 'Logo dark' })).toBeInTheDocument();
        expect(dialog.getByRole('link', { name: 'Download original' })).toHaveAttribute(
            'href',
            `${base}/assets/${folderProps.assets.data[0]!.id}/download`,
        );
    });
});

describe('locked link', () => {
    it('sends the password to unlock the link', async () => {
        const { user, visit } = renderPage(SharedUnlock, { props: unlockProps, shared: unlockShared });

        await user.type(screen.getByLabelText('Password'), 'letmein');
        await user.click(screen.getByRole('button', { name: 'Open' }));

        expect(lastVisit(visit)).toEqual({
            url: `/s/${unlockProps.share.token}/unlock`,
            method: 'post',
            data: { password: 'letmein' },
        });
    });
});
