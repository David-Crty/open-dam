import { fireEvent, render, screen } from '@testing-library/react';

import { props as documentProps } from '@tests/fixtures/Assets/Show/document';
import { props } from '@tests/fixtures/Assets/Show/default';
import AssetThumbnail from '@/components/asset-thumbnail';

describe('asset thumbnail', () => {
    it('shows the thumbnail on the asset color, and the kind of file when it fails', () => {
        const { container } = render(<AssetThumbnail asset={props.asset} />);
        const image = screen.getByRole('img');

        expect(image).toHaveAttribute('src', props.asset.urls.thumbnail);
        expect(container.firstElementChild).toHaveStyle({ backgroundColor: props.asset.dominant_color });

        fireEvent.error(image);

        expect(screen.queryByRole('img')).toBeNull();
        expect(screen.getByText(props.asset.extension)).toBeInTheDocument();
    });

    it('shows the kind of file without a thumbnail', () => {
        render(<AssetThumbnail asset={documentProps.asset} />);

        expect(screen.queryByRole('img')).toBeNull();
        expect(screen.getByText(documentProps.asset.extension)).toBeInTheDocument();
    });
});
