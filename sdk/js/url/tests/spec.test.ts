import { describe, expect, it } from 'vitest';

import spec from '../../../spec/transformations.json';
import { OpenDam, type Step, toTransformationString } from '../src';

describe('the cases every SDK shares', () => {
    it.each(spec.transformations)('writes $transformation', ({ transformation, steps }) => {
        expect(toTransformationString(steps as Step[])).toBe(transformation);
    });

    it.each(spec.urls)('builds $url', ({ instance, public_id, extension, transformation, url }) => {
        expect(new OpenDam(instance).imageUrl(public_id, extension, transformation)).toBe(url);
    });
});
