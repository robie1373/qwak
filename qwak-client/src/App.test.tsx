import { render, screen, waitFor } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import App from './App';

// Mock Tauri invoke
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn().mockResolvedValue('Hello from Qwak Core!')
}));

test('renders system message from core', async () => {
  render(<App />);
  await waitFor(() => {
    expect(screen.getByText('Hello from Qwak Core!')).toBeDefined();
  });
});
