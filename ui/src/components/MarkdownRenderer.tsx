import Markdown from 'react-markdown';
import { Prism as SyntaxHighlighter } from 'react-syntax-highlighter';
import { atomDark } from 'react-syntax-highlighter/dist/esm/styles/prism';

interface MarkdownRendererProps {
    content: string;
}

export function MarkdownRenderer({ content }: MarkdownRendererProps) {
    return (
        <Markdown
            components={{
                code(props) {
                    const { children, className, ...rest } = props; // Removed 'node'
                    const match = /language-(\w+)/.exec(className || '');
                    return match ? (
                        <SyntaxHighlighter
                            PreTag="div"
                            children={String(children).replace(/\n$/, '')}
                            language={match[1]}
                            style={atomDark}
                            customStyle={{
                                backgroundColor: '#111',
                                padding: '1rem',
                                borderRadius: '0.25rem',
                                margin: '0.5rem 0',
                                border: '1px solid #333'
                            }}
                        />
                    ) : (
                        <code {...rest} className="bg-[#333] px-1 py-0.5 rounded text-sm text-green-400"> {/* Changed {...props} to {...rest} */}
                            {children}
                        </code>
                    );
                },
                // Customize other elements for terminal look
                h1: ({ children }) => <h1 className="text-xl font-bold text-green-500 mt-4 mb-2 border-b border-green-900 pb-1">{children}</h1>,
                h2: ({ children }) => <h2 className="text-lg font-bold text-green-400 mt-4 mb-2">{children}</h2>,
                h3: ({ children }) => <h3 className="text-md font-bold text-green-300 mt-3 mb-1">{children}</h3>,
                p: ({ children }) => <p className="mb-2 leading-relaxed text-gray-300">{children}</p>,
                ul: ({ children }) => <ul className="list-disc list-inside mb-2 text-gray-300">{children}</ul>,
                ol: ({ children }) => <ol className="list-decimal list-inside mb-2 text-gray-300">{children}</ol>,
                li: ({ children }) => <li className="mb-1">{children}</li>,
                a: ({ href, children }) => <a href={href} target="_blank" rel="noopener noreferrer" className="text-blue-400 hover:underline">{children}</a>,
                blockquote: ({ children }) => <blockquote className="border-l-4 border-gray-600 pl-4 py-1 my-2 text-gray-400 italic bg-[#222]">{children}</blockquote>,
            }}
        >
            {content}
        </Markdown>
    );
}
