import { HttpNetworkError } from '@inertiajs/core';
import { http } from '@inertiajs/react';

import { fakeHttp, lastRequest } from '@tests/fake-http';
import { postJson, uploadFile } from '@/lib/http';

describe('http', () => {
    it('posts JSON and returns the parsed answer', async () => {
        const request = fakeHttp(() => ({ body: { url: 'http://localhost/media/a.jpg' } }));

        await expect(postJson('/assets/1/urls', { transformation: 'w_10' })).resolves.toEqual({
            url: 'http://localhost/media/a.jpg',
        });
        expect(lastRequest(request)).toEqual({
            method: 'post',
            url: '/assets/1/urls',
            json: { transformation: 'w_10' },
        });
    });

    it('reports the first validation error, then the message, then the status', async () => {
        fakeHttp(() => ({ status: 422, body: { errors: { name: ['The name field is required.'] } } }));
        await expect(postJson('/x', {})).rejects.toThrow('The name field is required.');

        fakeHttp(() => ({ status: 400, body: { message: 'w_ must be a number.' } }));
        await expect(postJson('/x', {})).rejects.toThrow('w_ must be a number.');

        fakeHttp(() => ({ status: 500, body: 'oops' }));
        await expect(postJson('/x', {})).rejects.toThrow('Request failed with status 500');
    });

    it('reports a failed connection', async () => {
        http.setClient({ request: () => Promise.reject(new HttpNetworkError('Network error', '/x')) });

        await expect(uploadFile('/assets', {}, () => {})).resolves.toEqual({
            ok: false,
            error: 'The connection failed.',
        });
    });

    it('uploads a multipart form and reports its progress', async () => {
        const progress: number[] = [];
        http.setClient({
            request: async (config) => {
                config.onUploadProgress?.({ progress: 0.5, loaded: 5, total: 10 });
                return { status: 201, data: JSON.stringify({ id: 7 }), headers: {} };
            },
        });

        const result = await uploadFile('/assets', { folder_id: '3' }, (fraction) => progress.push(fraction));

        expect(result).toEqual({ ok: true, data: { id: 7 } });
        expect(progress).toEqual([0.5]);
    });
});
