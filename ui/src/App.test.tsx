import { render, screen, waitFor } from '@testing-library/react';
import { describe, it, expect, vi, beforeEach } from 'vitest';
import App from './App';

// Mock Setup
const invokeMock = vi.fn();
const listenMock = vi.fn();

vi.mock('@tauri-apps/api/core', () => ({
    invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock('@tauri-apps/api/event', () => ({
    listen: (...args: unknown[]) => listenMock(...args),
}));

describe('App', () => {
    beforeEach(() => {
        vi.clearAllMocks();

        invokeMock.mockImplementation((cmd) => {
            if (cmd === 'get_models') {
                return Promise.resolve([{ id: 'llama-3.3-70b', name: 'Llama 3.3 70B' }]);
            }
            if (cmd === 'list_conversations') {
                return Promise.resolve([]);
            }
            if (cmd === 'get_chat_history') {
                return Promise.resolve([]);
            }
            if (cmd === 'get_config') {
                return Promise.resolve({
                    base_url: 'https://api.venice.ai/api/v1',
                    api_key: 'sk-mock',
                    default_model: 'llama-3.3-70b',
                    system_prompt: null
                });
            }
            if (cmd === 'save_config') {
                return Promise.resolve();
            }
            return Promise.resolve(null);
        });

        listenMock.mockImplementation(() => {
            return Promise.resolve(() => { });
        });
    });

    it('renders terminal-style interface', async () => {
        render(<App />);

        // Check for session tab
        expect(screen.getByText('Session 1')).toBeInTheDocument();

        // Check for terminal welcome message
        await waitFor(() => {
            expect(screen.getByText('venice-ai v0.1.0')).toBeInTheDocument();
        });

        // Check for input prompt
        expect(screen.getByPlaceholderText('Enter command...')).toBeInTheDocument();
    });

    it('loads models on mount', async () => {
        render(<App />);

        await waitFor(() => {
            expect(invokeMock).toHaveBeenCalledWith('get_models');
        });
    });
});
