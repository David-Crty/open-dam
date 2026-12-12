import { screen } from '@testing-library/react';

import { fakeHttp, lastRequest, debounceElapsed } from '@tests/fake-http';
import { props, shared } from '@tests/fixtures/DynamicImages/Index/default';
import { props as disabled, shared as disabledShared } from '@tests/fixtures/DynamicImages/Index/disabled';
import { renderPage } from '@tests/render-page';
import DynamicImagesIndex from '@/pages/DynamicImages/Index';

function answer() {
    return fakeHttp(({ data }) => {
        const body = (typeof data === 'string' ? JSON.parse(data) : data) as Record<string, string>;
        const { transformation, ...source } = body;
        return {
            body: {
                url: `http://localhost/media/s--sig--/fetch/${transformation}/abc.jpg`,
                original: 'http://localhost/media/s--sig--/fetch/abc',
                transformation,
                steps: [],
                request: { organization: 1, ...source, type: source.source },
            },
        };
    });
}

function render(page = props, pageShared = shared) {
    return renderPage(DynamicImagesIndex, { props: page, shared: pageShared, url: '/dynamic-images' });
}

const website = props.locations[0]!;
const archive = props.locations[1]!;

describe('dynamic image transformation', () => {
    it('reads a file from a saved storage location by default', async () => {
        const request = answer();
        const { user } = render();
        await debounceElapsed();
        expect(request).toHaveBeenCalledTimes(0);
        expect(screen.getByLabelText('Location')).toHaveTextContent(`${website.name} · ${website.description}`);

        await user.type(screen.getByLabelText('Path'), 'brand/logo.png');
        await debounceElapsed();

        expect(lastRequest(request).json).toEqual({
            source: 'storage',
            location_id: website.id,
            path: 'brand/logo.png',
            transformation: 'c_fill,w_600,h_400,f_auto',
        });

        await user.click(screen.getByLabelText('Location'));
        await user.click(screen.getByRole('option', { name: `${archive.name} · ${archive.description}` }));
        await debounceElapsed();

        expect(lastRequest(request).json).toEqual(expect.objectContaining({ location_id: archive.id }));
    });

    it('signs URLs for an S3 object once the bucket and key are set', async () => {
        const request = answer();
        const { user } = render();
        await user.click(screen.getByRole('tab', { name: 'S3 bucket' }));
        await debounceElapsed();
        expect(request).toHaveBeenCalledTimes(0);
        expect(screen.getByText('Choose an image to see it transformed.')).toBeInTheDocument();

        await user.type(screen.getByLabelText('Bucket'), 'photos');
        await user.type(screen.getByLabelText('Key'), 'summer/beach.jpg');
        await user.type(screen.getByLabelText('Region (optional)'), 'eu-west-1');
        await debounceElapsed();

        expect(lastRequest(request)).toEqual({
            method: 'post',
            url: '/dynamic-images/urls',
            json: {
                source: 's3',
                bucket: 'photos',
                key: 'summer/beach.jpg',
                region: 'eu-west-1',
                transformation: 'c_fill,w_600,h_400,f_auto',
            },
        });
        expect(screen.getByRole('img', { name: 'Original' })).toHaveAttribute(
            'src',
            'http://localhost/media/s--sig--/fetch/abc',
        );
        expect(screen.getByRole('img', { name: 'Transformation preview' })).toHaveAttribute(
            'src',
            'http://localhost/media/s--sig--/fetch/c_fill,w_600,h_400,f_auto/abc.jpg',
        );
        await user.click(screen.getByRole('button', { name: 'Signed source' }));
        expect(screen.getByText(/"bucket": "photos"/)).toBeInTheDocument();
    });

    it('fetches a public URL through a preset', async () => {
        const request = answer();
        const { user } = render();

        await user.click(screen.getByRole('tab', { name: 'Public URL' }));
        await user.type(screen.getByLabelText('URL'), 'https://example.com/hero.jpg');
        await user.click(screen.getByRole('tab', { name: 'Preset' }));
        await debounceElapsed();

        expect(lastRequest(request).json).toEqual({
            source: 'url',
            url: 'https://example.com/hero.jpg',
            transformation: `t_${props.presets[0]!}`,
        });
    });

    it('reads local files under the source directory, keeping each source its own path', async () => {
        const request = answer();
        const { user } = render();
        await user.type(screen.getByLabelText('Path'), 'brand/logo.png');

        await user.click(screen.getByRole('tab', { name: 'Local file' }));
        expect(screen.getByLabelText('Path')).toHaveValue('');
        expect(screen.getByText(props.local_root)).toBeInTheDocument();
        await user.type(screen.getByLabelText('Path'), 'products/shoe.png');
        await debounceElapsed();

        expect(lastRequest(request).json).toEqual({
            source: 'local',
            path: 'products/shoe.png',
            transformation: 'c_fill,w_600,h_400,f_auto',
        });
        await user.click(screen.getByRole('tab', { name: 'Saved storage' }));
        expect(screen.getByLabelText('Path')).toHaveValue('brand/logo.png');
    });

    it('says how to turn the feature on', () => {
        render(disabled, disabledShared);

        expect(screen.getByText(/Ask a super admin to allow it/)).toBeInTheDocument();
        expect(screen.queryByLabelText('Bucket')).not.toBeInTheDocument();
    });
});
