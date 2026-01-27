import { useState, useEffect, useRef, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Plus, X, ChevronDown, Settings } from 'lucide-react';
import { MarkdownRenderer } from './components/MarkdownRenderer';
import { SettingsModal } from './components/SettingsModal';

interface Model {
  id: string;
  name: string;
}

interface Message {
  role: 'user' | 'assistant' | 'system';
  content: string;
  timestamp?: string;
}

interface Session {
  id: string;
  name: string;
  messages: Message[];
  convoId: string | null;
}

function App() {
  const [sessions, setSessions] = useState<Session[]>([
    { id: '1', name: 'Session 1', messages: [], convoId: null }
  ]);
  const [activeSessionId, setActiveSessionId] = useState('1');
  const [input, setInput] = useState('');
  const [isStreaming, setIsStreaming] = useState(false);
  const [models, setModels] = useState<Model[]>([]);
  const [selectedModel, setSelectedModel] = useState<string | null>(null);
  const [showModelDropdown, setShowModelDropdown] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [showSettings, setShowSettings] = useState(false);

  const terminalRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  const activeSession = sessions.find(s => s.id === activeSessionId) || sessions[0];

  function getTimestamp(): string {
    const now = new Date();
    return now.toLocaleTimeString('en-US', { hour12: false });
  }

  interface ConversationSummary {
    id: string;
    title: string;
    created_at: string;
    model: string | null;
    message_count: number;
  }

  interface BackendMessage {
    role: 'user' | 'assistant' | 'system';
    content: string | object | null;
  }

  // Fetch models and history
  const fetchData = useCallback(async () => {
    try {
      // Load Models
      const modelRes = await invoke<Model[]>('get_models');
      setModels(modelRes);
      if (modelRes.length > 0) {
        setSelectedModel(prev => prev ?? modelRes[0].id);
      }

      // Load History
      const conversations = await invoke<ConversationSummary[]>('list_conversations');

      if (conversations.length > 0) {
        const recent = conversations[0];
        const messages = await invoke<BackendMessage[]>('get_chat_history', { convoId: recent.id });

        const mappedMessages: Message[] = messages.map(m => ({
          role: m.role,
          content: typeof m.content === 'string' ? m.content : JSON.stringify(m.content || ''),
        }));

        setSessions([{
          id: '1',
          name: recent.title || 'History',
          messages: mappedMessages,
          convoId: recent.id
        }]);
        setActiveSessionId('1');
      }
    } catch (e) {
      console.error('Failed to init:', e);
      setError(`Failed to init: ${e}`);
    }
  }, []);

  // Initial load
  // Initial load
  useEffect(() => {
    // eslint-disable-next-line react-hooks/exhaustive-deps
    fetchData();
  }, [fetchData]);

  useEffect(() => {
    if (error) {
      const timer = setTimeout(() => setError(null), 5000);
      return () => clearTimeout(timer);
    }
  }, [error]);

  useEffect(() => {
    if (terminalRef.current) {
      terminalRef.current.scrollTop = terminalRef.current.scrollHeight;
    }
  }, [activeSession?.messages]);

  useEffect(() => {
    const buffer = { text: '' };
    let frameId: number | null = null;
    let lastFlushTime = 0;

    const flush = () => {
      if (buffer.text) {
        setSessions(prev => prev.map(session => {
          if (session.id !== activeSessionId) return session;
          const msgs = [...session.messages];
          const last = msgs[msgs.length - 1];
          if (last && last.role === 'assistant') {
            msgs[msgs.length - 1] = { ...last, content: last.content + buffer.text };
          } else {
            msgs.push({ role: 'assistant', content: buffer.text, timestamp: getTimestamp() });
          }
          return { ...session, messages: msgs };
        }));
        buffer.text = '';
        lastFlushTime = performance.now();
      }
      frameId = null;
    };

    const unlistenToken = listen<string>('chat-token', (event) => {
      buffer.text += event.payload;
      const now = performance.now();
      if (!frameId) {
        if (now - lastFlushTime > 16) {
          flush();
        } else {
          frameId = requestAnimationFrame(flush);
        }
      }
    });

    const unlistenDone = listen<void>('chat-done', () => {
      if (frameId) cancelAnimationFrame(frameId);
      flush(); // Flush remaining
      setIsStreaming(false);
    });

    return () => {
      unlistenToken.then(f => f());
      unlistenDone.then(f => f());
      if (frameId) cancelAnimationFrame(frameId);
    };
  }, [activeSessionId]);

  const addSession = useCallback(() => {
    const newId = String(Date.now());
    const newSession: Session = {
      id: newId,
      name: `Session ${sessions.length + 1}`,
      messages: [],
      convoId: null
    };
    setSessions(prev => [...prev, newSession]);
    setActiveSessionId(newId);
  }, [sessions.length]);

  const closeSession = useCallback((id: string, e: React.MouseEvent) => {
    e.stopPropagation();
    if (sessions.length === 1) return;
    const remaining = sessions.filter(s => s.id !== id);
    setSessions(remaining);
    if (activeSessionId === id) {
      setActiveSessionId(remaining[0].id);
    }
  }, [sessions, activeSessionId]);

  async function handleSend(e: React.FormEvent) {
    e.preventDefault();
    if (!input.trim() || isStreaming) return;

    const userMsg = input;
    setInput('');
    setIsStreaming(true);

    setSessions(prev => prev.map(session => {
      if (session.id !== activeSessionId) return session;
      return {
        ...session,
        messages: [...session.messages, { role: 'user', content: userMsg, timestamp: getTimestamp() }]
      };
    }));

    // Add placeholder for assistant response
    setSessions(prev => prev.map(session => {
      if (session.id !== activeSessionId) return session;
      return {
        ...session,
        messages: [...session.messages, { role: 'assistant', content: '', timestamp: getTimestamp() }]
      };
    }));

    try {
      const newConvoId = await invoke<string>('start_chat_stream', {
        message: userMsg,
        model: selectedModel,
        convoId: activeSession.convoId,
      });

      setSessions(prev => prev.map(session => {
        if (session.id !== activeSessionId) return session;
        return { ...session, convoId: newConvoId };
      }));
    } catch (err) {
      console.error(err);
      setIsStreaming(false);
      const errorMsg = `Error: ${err}`;
      setError(errorMsg);
      setSessions(prev => prev.map(session => {
        if (session.id !== activeSessionId) return session;
        return {
          ...session,
          messages: [...session.messages, { role: 'system', content: errorMsg, timestamp: getTimestamp() }]
        };
      }));
    }
  }

  const focusInput = () => {
    inputRef.current?.focus();
  };

  return (
    <div className="flex flex-col h-screen bg-[#1c1c1c] font-mono text-sm select-none" onClick={focusInput}>
      {/* Error Toast */}
      {error && (
        <div className="absolute top-12 left-1/2 transform -translate-x-1/2 bg-red-900/90 text-red-200 px-4 py-2 rounded-md border border-red-700 shadow-lg z-50 animate-in fade-in slide-in-from-top-2">
          <span className="font-bold mr-2">[ERROR]</span>
          {error}
          <button onClick={() => setError(null)} className="ml-4 hover:text-white">x</button>
        </div>
      )}

      {/* Title Bar with Tabs */}
      <div className="flex items-center bg-[#2d2d2d] border-b border-[#3d3d3d]" data-tauri-drag-region>
        {/* Traffic Lights Spacer (for macOS) */}
        <div className="w-20 h-10" data-tauri-drag-region />

        {/* Tabs */}
        <div className="flex items-center flex-1 gap-0.5 h-10 overflow-x-auto" data-tauri-drag-region>
          {sessions.map(session => (
            <button
              key={session.id}
              onClick={() => setActiveSessionId(session.id)}
              className={`group flex items-center gap-2 px-4 py-2 text-xs transition-colors ${session.id === activeSessionId
                ? 'bg-[#1c1c1c] text-white border-t border-l border-r border-[#3d3d3d] rounded-t-md -mb-px'
                : 'text-gray-400 hover:text-gray-200 hover:bg-[#252525]'
                }`}
            >
              <span>{session.name}</span>
              {sessions.length > 1 && (
                <X
                  size={12}
                  className="opacity-0 group-hover:opacity-100 hover:text-red-400 transition-opacity"
                  onClick={(e) => closeSession(session.id, e)}
                />
              )}
            </button>
          ))}
          <button
            onClick={addSession}
            className="p-2 text-gray-500 hover:text-gray-300 transition-colors"
            title="New Session"
          >
            <Plus size={14} />
          </button>
        </div>

        {/* Model Selector */}
        <div className="relative mr-4">
          <button
            onClick={() => setShowModelDropdown(!showModelDropdown)}
            className="flex items-center gap-1 px-2 py-1 text-xs text-gray-400 hover:text-gray-200 bg-[#252525] rounded border border-[#3d3d3d] transition-colors"
          >
            <span className="max-w-[120px] truncate">{selectedModel || 'Select Model'}</span>
            <ChevronDown size={12} />
          </button>
          {showModelDropdown && (
            <div className="absolute right-0 top-full mt-1 w-64 max-h-48 overflow-y-auto bg-[#252525] border border-[#3d3d3d] rounded shadow-lg z-50">
              {models.map(m => (
                <button
                  key={m.id}
                  onClick={() => {
                    setSelectedModel(m.id);
                    setShowModelDropdown(false);
                  }}
                  className={`w-full text-left px-3 py-2 text-xs hover:bg-[#3d3d3d] transition-colors ${m.id === selectedModel ? 'text-green-400' : 'text-gray-300'
                    }`}
                >
                  {m.name}
                </button>
              ))}
            </div>
          )}
        </div>
        {/* Settings Button */}
        <button
          onClick={() => setShowSettings(true)}
          className="p-2 text-gray-400 hover:text-gray-200 bg-[#252525] rounded border border-[#3d3d3d] transition-colors mr-4"
          title="Settings"
        >
          <Settings size={14} />
        </button>
      </div>

      {/* Terminal Output Area */}
      <div
        ref={terminalRef}
        className="flex-1 overflow-y-auto p-4 text-gray-100 leading-relaxed"
        style={{ fontFamily: '"SF Mono", "Menlo", "Monaco", "Courier New", monospace' }}
      >
        {activeSession.messages.length === 0 ? (
          <div className="text-gray-500">
            <p className="text-green-400">venice-ai v0.1.0</p>
            <p className="text-gray-500 mt-1">Type a message to start chatting with the AI.</p>
            <p className="text-gray-600 mt-4">Model: <span className="text-gray-400">{selectedModel || 'none'}</span></p>
          </div>
        ) : (
          activeSession.messages.map((msg, idx) => (
            <div key={idx} className="mb-3">
              {msg.role === 'user' ? (
                <div className="flex gap-2">
                  <span className="text-green-500 font-bold shrink-0">{'>'}</span>
                  <span className="text-gray-200 whitespace-pre-wrap">{msg.content}</span>
                </div>
              ) : msg.role === 'system' ? (
                <div className="text-red-400">
                  <span className="font-bold mr-2 text-xs">[SYSTEM]</span>
                  {msg.content}
                </div>
              ) : (
                <div className="flex gap-2 text-gray-300">
                  <span className="text-blue-500 font-bold shrink-0">AI</span>
                  <div className="flex-1 min-w-0">
                    <MarkdownRenderer content={msg.content} />
                    {msg.timestamp && <span className="text-xs text-gray-600 block mt-1">{msg.timestamp}</span>}
                  </div>
                </div>
              )}
              {isStreaming && idx === activeSession.messages.length - 1 && msg.role === 'assistant' && (
                <span className="inline-block w-2 h-4 bg-green-400 ml-0.5 animate-pulse" />
              )}
            </div>
          ))
        )}
      </div>

      {/* Input Area */}
      <div className="p-4 bg-[#2d2d2d] border-t border-[#3d3d3d]">
        <div className="flex gap-2 items-center">
          <span className="text-green-500 font-bold">{'>'}</span>
          <input
            ref={inputRef}
            type="text"
            value={input}
            onChange={(e) => setInput(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Enter' && !e.shiftKey) {
                handleSend(e); // Changed from handleSubmit to handleSend to match original function name
              }
            }}
            placeholder="Enter command..."
            className="flex-1 bg-transparent text-gray-100 focus:outline-none placeholder-gray-500"
            autoFocus
          />
          {isStreaming && (
            <span className="text-gray-500 text-xs animate-pulse">streaming...</span>
          )}
        </div>
      </div>

      <SettingsModal
        isOpen={showSettings}
        onClose={() => setShowSettings(false)}
        onConfigUpdate={fetchData}
      />
    </div>
  );
}

export default App;
