import { useEffect, useState } from 'react';

import { Ghost } from './ghost';
import { Tag } from './label';

const HARNESSES = ['claude-code', 'codex', 'pi', 'any ACP agent'];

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
    <header
      id='top'
      className='mx-auto flex max-w-[1120px] flex-col items-center px-5 pt-14 pb-12 text-center sm:px-6 sm:pt-[88px] sm:pb-[72px]'
    >
      <button
        type='button'
        onClick={wake}
        onPointerEnter={() => setAwake(true)}
        className='group flex flex-col items-center'
        aria-label='Wake mikage and open the live demo'
      >
        <div className='hidden sm:block'>
          <Ghost size={112} awake={awake} float follow={awake} />
        </div>
        <div className='sm:hidden'>
          <Ghost size={84} awake={awake} float follow={awake} />
        </div>
        <span
          className={`border-line-strong mt-3.5 flex size-[76px] flex-col justify-between rounded-2xl border bg-gradient-to-b from-[#2a2a2a] to-[#121212] px-3 py-2.5 text-left transition-transform duration-100 sm:mt-[18px] sm:size-24 sm:rounded-[20px] sm:px-3.5 sm:py-3 ${pressed || awake ? 'translate-y-[3px] shadow-[0_4px_14px_-8px_#000,inset_0_1px_0_#ffffff22]' : 'shadow-[0_12px_32px_-10px_#000,inset_0_1px_0_#ffffff22] group-hover:-translate-y-px'}`}
        >
          <span className='text-ink-2 self-end font-mono text-[16px] sm:text-[19px]'>
            ⌘
          </span>
          <span className='text-ink font-mono text-[14px] sm:text-[16px]'>
            K
          </span>
        </span>
        <span className='text-ink-3 mt-3 font-mono text-[12px] tracking-[0.08em] uppercase sm:mt-3.5'>
          {awake ? 'Awake. The demo is below' : 'Click to wake it'}
        </span>
      </button>

      <h1 className='mt-9 max-w-[900px] text-[46px] leading-none font-[540] tracking-[-0.055em] sm:mt-11 sm:text-[76px]'>
        Every agent. One window.
      </h1>
      <p className='text-ink-2 mt-[18px] max-w-[600px] text-[16px] leading-[1.6] sm:mt-6 sm:text-[18px] sm:leading-[1.65]'>
        mikage runs Claude Code, Codex and pi side by side, each in its own
        worktree, and tells you the moment one of them needs you. Native, from
        the server to the pixels.
      </p>

      <div className='mt-7 flex w-full flex-col gap-2.5 font-mono text-[14px] sm:mt-9 sm:w-auto sm:flex-row sm:flex-wrap sm:justify-center sm:gap-3 sm:text-[13px]'>
        <a
          href='#demo'
          onClick={wake}
          className='bg-ink flex h-12 items-center justify-center gap-2.5 rounded-[10px] px-[18px] font-bold text-black transition-opacity hover:opacity-90 sm:h-auto sm:py-3'
        >
          Try the live demo
          <span className='hidden rounded border border-black/20 px-[5px] font-normal sm:inline'>
            ⌘K
          </span>
        </a>
        <a
          href='#install'
          className='border-line-strong hover:bg-raised flex h-12 items-center justify-center rounded-[10px] border px-[18px] transition-colors sm:h-auto sm:py-3'
        >
          Install from source
        </a>
      </div>

      <div className='mt-7 flex flex-wrap items-center justify-center gap-2.5 sm:mt-10'>
        <span className='text-ink-3 hidden font-mono text-[12px] tracking-[0.08em] uppercase sm:inline'>
          Runs
        </span>
        {HARNESSES.map((harness) => (
          <Tag key={harness} name>
            {harness}
          </Tag>
        ))}
      </div>
    </header>
  );
}
