import { render, screen, waitFor } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import App from './App';

// Mock Tauri invoke
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn((cmd) => {
    if (cmd === 'greet_core') return Promise.resolve('Hello from Qwak Core!');
    if (cmd === 'get_peers') return Promise.resolve([{ name: 'Alpha-Node', ip: '127.0.0.1', online: true }]);
    return Promise.resolve();
  })
}));

// Mock Tauri event listen
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {}))
}));

test('renders system message and peer list', async () => {
  render(<App />);
  await waitFor(() => {
    expect(screen.getByText('Hello from Qwak Core!')).toBeDefined();
    expect(screen.getByText('Alpha-Node')).toBeDefined();
  });
});
