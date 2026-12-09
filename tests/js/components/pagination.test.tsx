import { screen } from '@testing-library/react';

import { renderPage } from '@tests/render-page';
import Pagination from '@/components/pagination';
import type { PaginationLink } from '@/types';

const links: PaginationLink[] = [
    { url: null, label: '&laquo; Previous', active: false },
    { url: '/library?page=1', label: '1', active: true },
    { url: '/library?page=2', label: '2', active: false },
    { url: '/library?page=2', label: 'Next &raquo;', active: false },
];

describe('pagination', () => {
    it('links to each page, and to the next one', () => {
        renderPage(Pagination, { props: { links }, shared: { name: 'Open DAM', auth: null, status: null } });

        expect(screen.getByRole('link', { name: '2' })).toHaveAttribute('href', '/library?page=2');
        expect(screen.getByRole('link', { name: 'Next »' })).toBeInTheDocument();
        expect(screen.getByText('« Previous')).toBeInTheDocument();
    });

    it('is hidden when everything fits on one page', () => {
        const { container } = renderPage(Pagination, {
            props: { links: [links[0]!, links[1]!, { ...links[3]!, url: null }] },
            shared: { name: 'Open DAM', auth: null, status: null },
        });

        expect(container).toBeEmptyDOMElement();
    });
});
