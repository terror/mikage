import { useState } from 'react';

import { Label } from './label';

const TABS = [
  {
    name: 'From source',
    note: 'Needs Rust and just, plus an agent CLI: claude, codex or pi.',
    code: 'git clone https://github.com/terror/mikage\ncd mikage\njust app',
  },
  {
    name: 'Add an agent',
    note: 'Any Agent Client Protocol agent, in <data>/harnesses.toml.',
    code: '[my-agent]\nprogram = "my-agent"\nargs = ["--acp"]',
  },
  {
    name: 'From the terminal',
    note: 'The same server, driven from a shell.',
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
    <section id='install' className='mx-auto max-w-3xl scroll-mt-20 px-6 pt-28'>
      <div className='text-center'>
        <Label>Install</Label>
        <h2 className='mt-4 text-[40px] font-[540] tracking-[-0.045em]'>
          Run it tonight.
        </h2>
      </div>
      <div className='border-line bg-panel mx-auto mt-8 inline-flex w-full justify-center gap-1 rounded-xl border p-1 font-mono text-[13px]'>
        {TABS.map((item, index) => (
          <button
            key={item.name}
            type='button'
            onClick={() => setTab(index)}
            className={`flex-1 rounded-lg px-3 py-2 transition-colors ${index === tab ? 'bg-raised text-ink' : 'text-ink-3 hover:text-ink-2'}`}
          >
            {item.name}
          </button>
        ))}
      </div>
      <div className='border-line mt-3 overflow-hidden rounded-xl border'>
        <div className='border-line flex items-center justify-between border-b px-5 py-3'>
          <span className='text-ink-3 text-[13px]'>{current.note}</span>
          <button
            type='button'
            onClick={copy}
            className='text-ink-2 hover:text-ink font-mono text-[12px]'
          >
            {copied ? 'Copied' : 'Copy'}
          </button>
        </div>
        <pre className='bg-black px-5 py-4 font-mono text-[14px] leading-[1.8]'>
          {current.code.split('\n').map((line) => (
            <div key={line}>
              <span className='text-ink-3 select-none'>
                {tab === 1 ? '' : '$ '}
              </span>
              {line}
            </div>
          ))}
        </pre>
      </div>
    </section>
  );
}
