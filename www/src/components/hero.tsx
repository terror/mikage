import { useEffect, useState } from 'react';

import { Ghost } from './ghost';

export function Hero({ onWake }: { onWake: () => void }) {
  const [awake, setAwake] = useState(false);
  const [pressed, setPressed] = useState(false);

  const wake = () => {
    setAwake(true);
    setPressed(true);
    window.setTimeout(() => setPressed(false), 140);
    onWake();
  };

  useEffect(() => {
    const down = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key === 'k') {
        event.preventDefault();
        setAwake(true);
        onWake();
      }
    };

    window.addEventListener('keydown', down);
    return () => window.removeEventListener('keydown', down);
  }, [onWake]);

  return (
    <header className='mx-auto flex max-w-6xl flex-col items-center px-6 pt-20 pb-16 text-center'>
      <button
        type='button'
        onClick={wake}
        onPointerEnter={() => setAwake(true)}
        className='group flex flex-col items-center'
        aria-label='Wake mikage and open the live demo'
      >
        <Ghost size={96} awake={awake} float follow={awake} />
        <span
          className={`border-line-strong mt-5 flex h-[88px] w-[88px] flex-col justify-between rounded-[18px] border bg-gradient-to-b from-[#2a2a2a] to-[#121212] p-3 text-left shadow-[0_10px_30px_-10px_#000,inset_0_1px_0_#ffffff22] transition-transform duration-100 ${pressed ? 'translate-y-[3px] shadow-[0_4px_14px_-8px_#000,inset_0_1px_0_#ffffff22]' : 'group-hover:-translate-y-px'}`}
        >
          <span className='text-ink-2 self-end font-mono text-[18px]'>⌘</span>
          <span className='text-ink font-mono text-[15px]'>K</span>
        </span>
        <span className='text-ink-3 mt-3 font-mono text-[12px]'>
          {awake ? 'Press it' : 'Wake it up'}
        </span>
      </button>

      <h1 className='mt-10 max-w-4xl text-[52px] leading-[1.02] font-[540] tracking-[-0.055em] sm:text-[76px]'>
        Every agent. One window.
      </h1>
      <p className='text-ink-2 mt-6 max-w-xl text-[18px] leading-[1.65]'>
        mikage runs Claude Code, Codex and pi side by side, each in its own
        worktree, and tells you the moment one of them needs you. Native, from
        the server to the pixels.
      </p>

      <div className='mt-9 flex flex-wrap items-center justify-center gap-3 font-mono text-[13px]'>
        <a
          href='#demo'
          className='bg-ink rounded-full px-5 py-2.5 font-bold text-black transition-opacity hover:opacity-90'
        >
          Try the live demo ↓
        </a>
        <a
          href='#install'
          className='border-line-strong text-ink hover:bg-raised rounded-full border px-5 py-2.5 transition-colors'
        >
          Install from source
        </a>
      </div>
    </header>
  );
}
