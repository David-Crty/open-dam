import { screen } from '@testing-library/react';

import { props, shared } from '@tests/fixtures/Settings/Instance/default';
import { lastVisit, renderPage } from '@tests/render-page';
import Instance from '@/pages/Settings/Instance';

describe('instance settings', () => {
    it('saves the instance settings', async () => {
        const { user, visit } = renderPage(Instance, { props, shared, url: '/settings/instance' });

        await user.clear(screen.getByLabelText('Largest output (pixels)'));
        await user.type(screen.getByLabelText('Largest output (pixels)'), '8000');
        await user.click(screen.getByRole('switch', { name: 'Allow dynamic images' }));
        await user.clear(screen.getByLabelText('Local source directory'));
        await user.type(screen.getByLabelText('Local source directory'), '/srv/sources');
        await user.click(screen.getByRole('button', { name: 'Save' }));

        expect(lastVisit(visit)).toEqual({
            url: '/settings/instance',
            method: 'put',
            data: {
                ...props.settings,
                max_dimension: 8000,
                dynamic_images: true,
                dynamic_local_root: '/srv/sources',
            },
        });
    });
});
