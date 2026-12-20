import { useEffect, useState } from 'react';

import { Ghost } from './ghost';
import { Harnesses } from './harnesses';

export function Hero({ onWake }: { onWake: () => void }) {
  const [awake, setAwake] = useState(false);

  const wake = () => {
    setAwake(true);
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
        className='flex flex-col items-center'
        aria-label='Wake mikage and watch the demo'
      >
        <div className='hidden sm:block'>
          <Ghost size={112} awake={awake} float follow={awake} />
        </div>
        <div className='sm:hidden'>
          <Ghost size={84} awake={awake} float follow={awake} />
        </div>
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
          Watch the demo
        </a>
        <a
          href='https://github.com/terror/mikage'
          className='border-line-strong hover:bg-raised flex h-12 items-center justify-center rounded-[10px] border px-[18px] transition-colors sm:h-auto sm:py-3'
        >
          View source
        </a>
      </div>

      <Harnesses />
    </header>
  );
}
