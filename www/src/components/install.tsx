import { useState } from 'react';

import { Keys, Label } from './label';

const TABS = [
  {
    name: 'From source',
    note: 'Clone, build, open. The app starts its own local server.',
    shell: true,
    code: 'git clone https://github.com/terror/mikage\ncd mikage\njust app',
  },
  {
    name: 'Add an agent',
    note: 'Any Agent Client Protocol agent, in <data>/harnesses.toml.',
    shell: false,
    code: '[my-agent]\nprogram = "my-agent"\nargs = ["--acp"]',
  },
  {
    name: 'From the terminal',
    note: 'The same server, driven from a shell.',
    shell: true,
    code: 'mikage thread new "Fix flaky test"\nmikage thread send <thread> "Make it pass"\nmikage thread watch <thread>',
  },
];

export function Install() {
  const [tab, setTab] = useState(0);
  const [copied, setCopied] = useState(false);

  const current = TABS[tab];

  const copy = async () => {
    await navigator.clipboard.writeText(current.code);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1200);
  };

  return (
    <section
      id='install'
      className='mx-auto grid max-w-[1120px] scroll-mt-20 items-start gap-6 px-5 pt-20 sm:px-6 sm:pt-32 md:grid-cols-[minmax(0,1fr)_minmax(0,1.4fr)] md:gap-12'
    >
      <div>
        <Label>Install</Label>
        <h2 className='mt-3 text-[36px] leading-[1.05] font-[540] tracking-[-0.05em] sm:mt-4 sm:text-[54px] sm:leading-[1.02] sm:tracking-[-0.055em]'>
          Run it tonight.
        </h2>
        <p className='text-ink-2 mt-[18px] text-[16px] leading-[1.65]'>
          Needs Rust and just, plus an agent CLI: claude, codex or pi. macOS
          first; Linux builds from the same source.
        </p>
      </div>
      <div className='border-line overflow-hidden rounded-[14px] border'>
        <div className='border-line flex overflow-x-auto border-b font-mono text-[13px] whitespace-nowrap sm:grid sm:grid-cols-3'>
          {TABS.map((item, index) => (
            <button
              key={item.name}
              type='button'
              onClick={() => setTab(index)}
              className={`border-line border-r px-3.5 py-[13px] transition-colors last:border-r-0 ${index === tab ? 'bg-panel text-ink shadow-[inset_0_-2px_0_#ff8fa3]' : 'text-ink-3 hover:text-ink-2'}`}
            >
              {item.name}
            </button>
          ))}
        </div>
        <div className='border-line flex items-center justify-between gap-3 border-b px-4 py-3 sm:px-5'>
          <span className='text-ink-3 text-[13px]'>{current.note}</span>
          <button
            type='button'
            onClick={copy}
            className='text-ink-2 hover:text-ink flex shrink-0 items-center gap-1.5 font-mono text-[12px]'
          >
            {copied ? 'Copied' : 'Copy'}
            <span className='hidden sm:inline-flex'>
              <Keys keys={['⌘', 'C']} />
            </span>
          </button>
        </div>
        <pre className='min-h-[120px] overflow-x-auto bg-black p-4 font-mono text-[13px] leading-[1.85] sm:p-5 sm:text-[14px]'>
          {current.code.split('\n').map((line) => (
            <div key={line}>
              {current.shell && (
                <span className='text-ink-3 select-none'>$ </span>
              )}
              {line}
            </div>
          ))}
        </pre>
      </div>
    </section>
  );
}
