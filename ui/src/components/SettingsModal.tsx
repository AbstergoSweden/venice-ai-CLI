import React, { useEffect, useState } from 'react';
import { X, Save, Eye, EyeOff } from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';

interface Config {
    base_url: string;
    api_key: string | null;
    default_model: string;
    system_prompt: string | null;
}

interface SettingsModalProps {
    isOpen: boolean;
    onClose: () => void;
    onConfigUpdate: () => void;
}

export function SettingsModal({ isOpen, onClose, onConfigUpdate }: SettingsModalProps) {
    const [apiKey, setApiKey] = useState('');
    const [systemPrompt, setSystemPrompt] = useState('');
    const [showKey, setShowKey] = useState(false);
    const [loading, setLoading] = useState(false);
    const [error, setError] = useState<string | null>(null);

    useEffect(() => {
        if (isOpen) {
            loadConfig();
        }
    }, [isOpen]);

    async function loadConfig() {
        try {
            setLoading(true);
            setError(null);
            const cfg = await invoke<Config>('get_config');
            setApiKey(cfg.api_key || '');
            setSystemPrompt(cfg.system_prompt || '');
        } catch (e) {
            console.error('Failed to load config:', e);
            setError('Failed to load settings');
        } finally {
            setLoading(false);
        }
    }

    async function handleSave() {
        try {
            setLoading(true);
            setError(null);
            await invoke('save_config', {
                apiKey: apiKey,
                systemPrompt: systemPrompt
            });
            onConfigUpdate();
            onClose();
        } catch (e) {
            console.error('Failed to save config:', e);
            setError(`Failed to save: ${e}`);
        } finally {
            setLoading(false);
        }
    }

    if (!isOpen) return null;

    return (
        <div className="fixed inset-0 bg-black/50 backdrop-blur-sm flex items-center justify-center z-50">
            <div className="bg-[#1c1c1c] border border-[#3d3d3d] rounded-lg shadow-2xl w-[500px] max-w-full text-gray-200 flex flex-col max-h-[90vh]">
                {/* Header */}
                <div className="flex items-center justify-between px-4 py-3 border-b border-[#3d3d3d]">
                    <h2 className="font-bold text-gray-100">Settings</h2>
                    <button onClick={onClose} className="text-gray-400 hover:text-white transition-colors">
                        <X size={18} />
                    </button>
                </div>

                {/* Body */}
                <div className="p-6 space-y-6 overflow-y-auto">
                    {error && (
                        <div className="bg-red-900/50 border border-red-800 text-red-200 px-3 py-2 rounded text-sm mb-4">
                            {error}
                        </div>
                    )}

                    {/* API Key */}
                    <div className="space-y-2">
                        <label className="block text-xs font-bold text-gray-400 uppercase tracking-wider">
                            Venice API Key
                        </label>
                        <div className="relative">
                            <input
                                type={showKey ? "text" : "password"}
                                value={apiKey}
                                onChange={(e) => setApiKey(e.target.value)}
                                placeholder="sk-..."
                                className="w-full bg-[#111] border border-[#3d3d3d] rounded px-3 py-2 text-sm text-gray-200 focus:outline-none focus:border-green-500 transition-colors pr-10"
                            />
                            <button
                                onClick={() => setShowKey(!showKey)}
                                className="absolute right-3 top-1/2 transform -translate-y-1/2 text-gray-500 hover:text-gray-300"
                            >
                                {showKey ? <EyeOff size={14} /> : <Eye size={14} />}
                            </button>
                        </div>
                        <p className="text-xs text-gray-500">
                            Leave blank to remove. 'sk-****' indicates an existing key is set.
                        </p>
                    </div>

                    {/* System Prompt */}
                    <div className="space-y-2">
                        <label className="block text-xs font-bold text-gray-400 uppercase tracking-wider">
                            System Prompt
                        </label>
                        <textarea
                            value={systemPrompt}
                            onChange={(e) => setSystemPrompt(e.target.value)}
                            placeholder="You are a helpful assistant..."
                            className="w-full bg-[#111] border border-[#3d3d3d] rounded px-3 py-2 text-xs text-gray-200 focus:outline-none focus:border-green-500 transition-colors h-32 resize-none leading-relaxed"
                        />
                    </div>
                </div>

                {/* Footer */}
                <div className="px-4 py-3 border-t border-[#3d3d3d] flex justify-end gap-3 bg-[#252525] rounded-b-lg">
                    <button
                        onClick={onClose}
                        className="px-4 py-2 text-xs text-gray-400 hover:text-white hover:bg-[#3d3d3d] rounded transition-colors"
                    >
                        Cancel
                    </button>
                    <button
                        onClick={handleSave}
                        disabled={loading}
                        className="flex items-center gap-2 px-4 py-2 text-xs bg-green-700 hover:bg-green-600 text-white rounded font-bold transition-colors disabled:opacity-50"
                    >
                        <Save size={14} />
                        {loading ? 'Saving...' : 'Save Settings'}
                    </button>
                </div>
            </div>
        </div>
    );
}
