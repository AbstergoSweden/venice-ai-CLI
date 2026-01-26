import { useState, useEffect, useRef, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Plus, X, ChevronDown } from 'lucide-react';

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
  const [models, setModels] = useState<Model[]>([]);
  const [selectedModel, setSelectedModel] = useState<string | null>(null);
  const [isStreaming, setIsStreaming] = useState(false);
  const [showModelDropdown, setShowModelDropdown] = useState(false);
  const terminalRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  const activeSession = sessions.find(s => s.id === activeSessionId) || sessions[0];

  useEffect(() => {
    fetchModels();
  }, []);

  useEffect(() => {
    if (terminalRef.current) {
      terminalRef.current.scrollTop = terminalRef.current.scrollHeight;
    }
  }, [activeSession?.messages]);

  useEffect(() => {
    const unlistenToken = listen<string>('chat-token', (event) => {
      setSessions(prev => prev.map(session => {
        if (session.id !== activeSessionId) return session;
        const msgs = [...session.messages];
        const last = msgs[msgs.length - 1];
        if (last && last.role === 'assistant') {
          msgs[msgs.length - 1] = { ...last, content: last.content + event.payload };
        } else {
          msgs.push({ role: 'assistant', content: event.payload, timestamp: getTimestamp() });
        }
        return { ...session, messages: msgs };
      }));
    });

    const unlistenDone = listen<void>('chat-done', () => {
      setIsStreaming(false);
    });

    return () => {
      unlistenToken.then(f => f());
      unlistenDone.then(f => f());
    };
  }, [activeSessionId]);

  function getTimestamp(): string {
    const now = new Date();
    return now.toLocaleTimeString('en-US', { hour12: false });
  }

  async function fetchModels() {
    try {
      const res = await invoke<Model[]>('get_models');
      setModels(res);
      if (res.length > 0 && !selectedModel) {
        setSelectedModel(res[0].id);
      }
    } catch (e) {
      console.error('Failed to fetch models:', e);
    }
  }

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
      setSessions(prev => prev.map(session => {
        if (session.id !== activeSessionId) return session;
        return {
          ...session,
          messages: [...session.messages, { role: 'system', content: `Error: ${err}`, timestamp: getTimestamp() }]
        };
      }));
    }
  }

  const focusInput = () => {
    inputRef.current?.focus();
  };

  return (
    <div className="flex flex-col h-screen bg-[#1c1c1c] font-mono text-sm select-none" onClick={focusInput}>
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
                  <span className="text-green-400 font-bold shrink-0">&gt;</span>
                  <span className="text-green-300">{msg.content}</span>
                </div>
              ) : msg.role === 'system' ? (
                <div className="text-red-400">
                  <span className="font-bold">[error]</span> {msg.content}
                </div>
              ) : (
                <div className="text-gray-200 whitespace-pre-wrap pl-4 border-l-2 border-[#3d3d3d]">
                  {msg.content}
                  {isStreaming && idx === activeSession.messages.length - 1 && (
                    <span className="inline-block w-2 h-4 bg-green-400 ml-0.5 animate-pulse" />
                  )}
                </div>
              )}
            </div>
          ))
        )}
      </div>

      {/* Input Area */}
      <div className="border-t border-[#3d3d3d] bg-[#252525] p-3">
        <form onSubmit={handleSend} className="flex items-center gap-2">
          <span className="text-green-400 font-bold">&gt;</span>
          <input
            ref={inputRef}
            type="text"
            value={input}
            onChange={(e) => setInput(e.target.value)}
            disabled={isStreaming}
            placeholder={isStreaming ? 'Waiting for response...' : 'Enter command...'}
            autoFocus
            className="flex-1 bg-transparent text-gray-100 placeholder-gray-600 outline-none caret-green-400 disabled:opacity-50"
            style={{ fontFamily: '"SF Mono", "Menlo", "Monaco", "Courier New", monospace' }}
          />
          {isStreaming && (
            <span className="text-gray-500 text-xs animate-pulse">streaming...</span>
          )}
        </form>
      </div>
    </div>
  );
}

export default App;
