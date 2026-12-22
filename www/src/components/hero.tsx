import { useEffect, useRef, useState } from 'react';

import { Mascot } from '../lib/mascot';
import { Ghost } from './ghost';
import { Harnesses } from './harnesses';

export function Hero({ live, onWake }: { live: boolean; onWake: () => void }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const mascot = useRef<Mascot>(null);
  const [flat, setFlat] = useState(false);

  useEffect(() => {
    if (!canvas.current) return;

    mascot.current = Mascot.start(canvas.current);
    if (!mascot.current) setFlat(true);

    return () => mascot.current?.stop();
  }, []);

  useEffect(() => {
    const down = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key === 'k') {
        event.preventDefault();
        onWake();
      }
    };

    window.addEventListener('keydown', down);
    return () => window.removeEventListener('keydown', down);
  }, [onWake]);

  return (
    <header
      id='top'
      className='relative -mt-14 mb-12 flex h-[clamp(760px,100svh,900px)] flex-col items-center px-5 pb-4 text-center sm:mb-16 sm:h-[clamp(720px,100svh,900px)] sm:px-6'
    >
      {!flat && (
        <canvas
          ref={canvas}
          aria-hidden='true'
          className='absolute inset-0 size-full'
        />
      )}
      <button
        type='button'
        onClick={() => mascot.current?.poke()}
        className='relative flex w-full max-w-[520px] grow items-center justify-center pt-14'
        aria-label='Poke the ghost'
      >
        {flat && <Ghost size={220} float follow />}
      </button>

      <h1 className='relative bg-[radial-gradient(70%_300%_at_50%_-90%,#fff,var(--color-ink)_50%,var(--color-ink-2))] bg-clip-text pb-[0.14em] text-[clamp(46px,7.2vw,104px)] leading-[1.05] font-[560] tracking-[-0.06em] text-balance text-transparent'>
        Every agent. One window.
      </h1>
      <p className='text-ink-2 relative mt-1 text-[18px] leading-[1.6] sm:text-[20px]'>
        Run your coding agents side by side.
      </p>

      <div className='relative mt-7 flex w-full flex-col gap-2.5 font-mono text-[14px] sm:w-auto sm:flex-row sm:justify-center sm:gap-3 sm:text-[13px]'>
        <a
          href='#demo'
          onClick={onWake}
          className='bg-ink flex h-12 items-center justify-center rounded-[10px] px-[18px] font-bold text-black transition-opacity hover:opacity-90'
        >
          {live ? 'Try the live demo' : 'Watch the demo'}
        </a>
        <a
          href='https://github.com/terror/mikage'
          className='border-line-strong hover:bg-raised flex h-12 items-center justify-center rounded-[10px] border px-[18px] transition-colors'
        >
          View source
        </a>
      </div>

      <Harnesses />
    </header>
  );
}
