import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';

import { fakeHttp, lastRequest } from '@tests/fake-http';
import TransformationEditor from '@/components/transformation-editor';
import { type Step, toTransformationString } from '@/lib/transformations';

function Harness({ initial, presets, error }: { initial: Step[]; presets?: string[]; error?: string }) {
    const [steps, setSteps] = useState(initial);

    return (
        <>
            <TransformationEditor value={steps} onChange={setSteps} presets={presets} error={error} />
            <output>{toTransformationString(steps)}</output>
        </>
    );
}

function setup(initial: Step[] = [{}], presets?: string[], error?: string) {
    const user = userEvent.setup();
    render(<Harness initial={initial} presets={presets} error={error} />);
    return { user, output: () => screen.getByRole('status').textContent };
}

describe('TransformationEditor', () => {
    it('resizes, and focuses only modes that cut or pad', async () => {
        const { user, output } = setup();

        await user.type(screen.getByLabelText('Width (px)'), '400');
        await user.type(screen.getByLabelText('Height (px)'), '300');
        expect(screen.queryByRole('button', { name: 'Focus north' })).not.toBeInTheDocument();

        await user.click(screen.getByLabelText('Resize mode'));
        await user.click(screen.getByRole('option', { name: 'Fill and crop' }));
        await user.click(screen.getByRole('button', { name: 'Focus north' }));

        expect(output()).toBe('c_fill,g_north,w_400,h_300');
        expect(screen.getByRole('button', { name: 'Focus north' })).toHaveAttribute('aria-pressed', 'true');
    });

    it('offers a crop region only when cropping', async () => {
        const { user, output } = setup([{ crop: 'crop', width: 100, height: 100 }]);

        await user.type(screen.getByLabelText('Left (px)'), '20');
        await user.type(screen.getByLabelText('Top (px)'), '10');

        expect(output()).toBe('c_crop,w_100,h_100,x_20,y_10');
    });

    it('adjusts with effects, including negative values, and clears them', async () => {
        const { user, output } = setup();

        await user.click(screen.getByRole('button', { name: 'Adjust' }));
        await user.type(screen.getByRole('textbox', { name: 'Brightness' }), '-20');
        await user.click(screen.getByRole('switch', { name: 'Negative' }));
        expect(output()).toBe('e_brightness:-20,e_negate');

        await user.clear(screen.getByRole('textbox', { name: 'Brightness' }));
        await user.click(screen.getByRole('switch', { name: 'Negative' }));
        expect(output()).toBe('');
    });

    it('folds settings away with a summary, and drags an effect on and off', async () => {
        const { user, output } = setup([{ effects: [{ effect: 'grayscale' }] }]);

        expect(screen.getByRole('switch', { name: 'Grayscale' })).toBeChecked();
        await user.click(screen.getByRole('button', { name: 'Adjust' }));
        expect(screen.queryByRole('switch', { name: 'Grayscale' })).not.toBeInTheDocument();
        await user.click(screen.getByRole('button', { name: /^Adjust\s*Grayscale$/ }));

        screen.getByRole('slider', { name: 'Blur' }).focus();
        await user.keyboard('{ArrowRight}{ArrowRight}');
        expect(output()).toBe('e_grayscale,e_blur:2');
        expect(screen.getByRole('textbox', { name: 'Blur' })).toHaveValue('2');

        await user.keyboard('{Home}');
        expect(output()).toBe('e_grayscale');
    });

    it('sets the output format, quality, and background', async () => {
        const { user, output } = setup([{ background: 'ff8800' }]);

        await user.click(screen.getByLabelText('Format'));
        await user.click(screen.getByRole('option', { name: 'AVIF' }));
        await user.type(screen.getByLabelText('Quality'), '60');
        expect(output()).toBe('b_rgb:ff8800,q_60,f_avif');

        await user.clear(screen.getByLabelText('Quality'));
        await user.type(screen.getByLabelText('Quality'), 'a');
        await user.click(screen.getByRole('button', { name: 'Clear background' }));
        expect(output()).toBe('q_auto,f_avif');
    });

    it('uses a preset alone, with optional adjustments after it', async () => {
        const { user, output } = setup([{ width: 200 }], ['card', 'hero']);

        await user.click(screen.getByRole('tab', { name: 'Preset' }));
        expect(output()).toBe('t_card');

        await user.click(screen.getByRole('combobox', { name: 'Preset' }));
        await user.click(screen.getByRole('option', { name: 't_hero' }));
        await user.click(screen.getByRole('button', { name: 'Add adjustments' }));
        await user.click(screen.getByRole('button', { name: 'Adjust' }));
        await user.click(screen.getByRole('switch', { name: 'Grayscale' }));
        expect(output()).toBe('t_hero/e_grayscale');

        await user.click(screen.getByRole('button', { name: 'Remove adjustment 1' }));
        expect(output()).toBe('t_hero');
    });

    it('remembers the custom steps and the preset when switching between them', async () => {
        const { user, output } = setup([{ width: 200 }], ['card']);

        await user.click(screen.getByRole('tab', { name: 'Preset' }));
        await user.click(screen.getByRole('tab', { name: 'Custom' }));
        expect(output()).toBe('w_200');
        expect(screen.queryByRole('combobox', { name: 'Preset' })).not.toBeInTheDocument();

        await user.click(screen.getByRole('tab', { name: 'Preset' }));
        expect(output()).toBe('t_card');
    });

    it('opens on the preset when the chain starts with one', () => {
        setup([{ preset: 'hero' }, { format: 'webp' }], ['hero']);

        expect(screen.getByRole('tab', { name: 'Preset' })).toHaveAttribute('aria-selected', 'true');
        expect(screen.getByText('Adjustment 1')).toBeInTheDocument();
    });

    it('offers no preset tab where presets are not allowed', () => {
        setup([{}]);

        expect(screen.queryByRole('tab', { name: 'Preset' })).not.toBeInTheDocument();
        expect(screen.getByRole('tab', { name: 'Custom' })).toHaveAttribute('aria-selected', 'true');
    });

    it('chains custom steps and removes them', async () => {
        const { user, output } = setup([{ width: 200 }], ['card']);

        await user.click(screen.getByRole('button', { name: 'Add step' }));
        await user.click(within(screen.getByRole('group', { name: 'Step 2' })).getByRole('button', { name: 'Adjust' }));
        await user.click(screen.getByRole('switch', { name: 'Grayscale' }));
        expect(output()).toBe('w_200/e_grayscale');

        await user.click(screen.getByRole('button', { name: 'Remove step 1' }));
        expect(output()).toBe('e_grayscale');
    });

    it('edits the raw string, parsed by the server', async () => {
        const request = fakeHttp(() => ({
            body: { transformation: 'w_100,h_50', steps: [{ width: 100, height: 50 }] },
        }));
        const { user, output } = setup([{ width: 10 }]);

        await user.click(screen.getByRole('tab', { name: 'Text' }));
        expect(screen.getByLabelText('Transformation')).toHaveValue('w_10');
        await user.clear(screen.getByLabelText('Transformation'));
        await user.type(screen.getByLabelText('Transformation'), 'h_50,w_100');

        await screen.findByText('w_100,h_50');
        expect(lastRequest(request)).toEqual({
            method: 'post',
            url: '/parsed-transformations',
            json: { transformation: 'h_50,w_100' },
        });
        expect(output()).toBe('w_100,h_50');

        await user.click(screen.getByRole('tab', { name: 'Custom' }));
        expect(screen.getByLabelText('Height (px)')).toHaveValue('50');
    });

    it('shows why the server refused the raw string, and the form error', async () => {
        fakeHttp(() => ({ status: 422, body: { errors: { transformation: ['"z_" isn\'t a supported parameter.'] } } }));
        const { user } = setup([{}], undefined, "A preset can't use another preset.");

        await user.click(screen.getByRole('tab', { name: 'Text' }));
        await user.type(screen.getByLabelText('Transformation'), 'z_1');

        expect(await screen.findByText('"z_" isn\'t a supported parameter.')).toBeInTheDocument();
        expect(screen.getByText("A preset can't use another preset.")).toBeInTheDocument();
    });
});
