import { screen, within } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/ShareLinks/Index/default';
import { lastVisit, renderPage } from '@tests/render-page';
import ShareLinksIndex from '@/pages/ShareLinks/Index';

const row = (name: string) => within(screen.getByText(name, { selector: 'p' }).closest('tr')!);
const agency = props.links.data.find((link) => link.name === 'For the agency')!;

describe('share links', () => {
    it('shows what each link shares and how it is protected', () => {
        renderPage(ShareLinksIndex, { props, shared, url: '/share-links' });

        expect(row('For the agency').getByRole('link', { name: 'Beach sunset' })).toHaveAttribute(
            'href',
            `/assets/${agency.asset_id}`,
        );
        expect(row('For the agency').getByText('Password')).toBeInTheDocument();
        expect(row('Press kit').getByRole('link', { name: 'Campaigns' })).toBeInTheDocument();
        expect(row('Press kit').getByText('Expired')).toBeInTheDocument();
    });

    it('warns when a link expires within a week', () => {
        const soon = { ...agency, expired: false, expires_at: new Date(Date.now() + 2.5 * 86400e3).toISOString() };
        renderPage(ShareLinksIndex, {
            props: { ...props, links: { ...props.links, data: [soon] } },
            shared,
            url: '/share-links',
        });

        expect(row('For the agency').getByText('Expires in 2 days')).toBeInTheDocument();
    });

    it('revokes a link after confirming', async () => {
        const { user, visit } = renderPage(ShareLinksIndex, { props, shared, url: '/share-links' });

        await user.click(row('For the agency').getByRole('button', { name: 'Revoke' }));
        await user.click(within(screen.getByRole('alertdialog')).getByRole('button', { name: 'Revoke link' }));

        expect(lastVisit(visit)).toEqual({ url: `/share-links/${agency.id}`, method: 'delete', data: {} });
    });

    it('lists active or expired links', async () => {
        const { user, visit } = renderPage(ShareLinksIndex, { props, shared, url: '/share-links' });

        expect(screen.getByRole('tab', { name: /^All\s*2$/ })).toHaveAttribute('aria-selected', 'true');
        await user.click(screen.getByRole('tab', { name: /^Expired/ }));

        expect(lastVisit(visit)).toEqual({ url: '/share-links', method: 'get', data: { status: 'expired' } });
    });

    it('says when nothing is shared', () => {
        renderPage(ShareLinksIndex, {
            props: { ...props, links: { ...props.links, data: [] }, counts: { all: 0, active: 0, expired: 0 } },
            shared,
            url: '/share-links',
        });

        expect(screen.getByText('Nothing is shared yet')).toBeInTheDocument();
    });
});
