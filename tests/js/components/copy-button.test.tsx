import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import { CopyField } from '@/components/copy-button';

describe('copy field', () => {
    it('copies the value and says so', async () => {
        const user = userEvent.setup();
        render(<CopyField value="http://localhost/s/abc" />);

        await user.click(screen.getByRole('button', { name: 'Copy' }));

        await expect(navigator.clipboard.readText()).resolves.toBe('http://localhost/s/abc');
        expect(screen.getByRole('button', { name: 'Copied' })).toBeInTheDocument();
    });
});
