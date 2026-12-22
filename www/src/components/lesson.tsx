import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

import { useRider } from '../lib/rider';
import { BASE, useSource } from '../lib/source';
import { Ghost } from './ghost';

type Step = { html: string; until?: string };

const WIDTH = 1256;

const BUTTON =
  'text-ink-2 hover:text-ink flex h-11 items-center px-3 text-[14px] transition-colors';

function Coach({
  at,
  onLeave,
  onRestart,
  onSkip,
  steps,
}: {
  at: number;
  onLeave: () => void;
  onRestart: () => void;
  onSkip: () => void;
  steps: Step[];
}) {
  const { rider, track } = useRider(at);
  const done = at === steps.length - 1;

  return (
    <header className='flex shrink-0 flex-wrap items-center gap-x-6 gap-y-1 px-3 pt-2 pb-3 sm:px-6 lg:flex-nowrap'>
      <div
        ref={track}
        className='relative flex h-14 shrink-0 items-center gap-8 px-6'
        aria-hidden='true'
      >
        {steps.map((step, index) => (
          <span
            key={step.html}
            data-dot
            data-eaten={index <= at ? '' : undefined}
            className={`dot ${index === steps.length - 1 ? 'dot-last' : ''}`}
          />
        ))}
        <div ref={rider} className='hopper [--ghost:44px]'>
          <div>
            <Ghost size='100%' float />
          </div>
        </div>
      </div>
      <div
        aria-live='polite'
        className='order-last w-full min-w-0 lg:order-none lg:w-auto lg:grow'
      >
        <p
          key={at}
          className='rise coach text-[16px] leading-[1.5] text-pretty sm:text-[18px]'
          dangerouslySetInnerHTML={{ __html: steps[at].html }}
        />
      </div>
      <div className='ml-auto flex shrink-0'>
        {done ? (
          <button type='button' onClick={onRestart} className={BUTTON}>
            Start over
          </button>
        ) : (
          <button type='button' onClick={onSkip} className={BUTTON}>
            Skip
          </button>
        )}
        <button
          type='button'
          onClick={onLeave}
          className={done ? `${BUTTON} !text-cheek` : BUTTON}
        >
          {done ? 'Finish' : 'Leave'}
        </button>
      </div>
    </header>
  );
}

function Live({ onLeave, steps }: { onLeave: () => void; steps: Step[] }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const stage = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(1);
  const [{ at, take }, setProgress] = useState({ at: 0, take: 0 });

  const skip = () => setProgress(({ at, take }) => ({ at: at + 1, take }));

  useEffect(() => {
    dialog.current?.showModal();
    document.documentElement.style.overflow = 'hidden';

    return () => {
      document.documentElement.style.overflow = '';
    };
  }, []);

  useEffect(() => {
    const element = stage.current;
    if (!element) return;

    const observer = new ResizeObserver(() =>
      setScale(Math.min(1, element.clientWidth / WIDTH))
    );

    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const hear = ({ data, origin, source }: MessageEvent) => {
      if (origin !== window.location.origin) return;
      if (source !== frame.current?.contentWindow) return;

      setProgress(({ at, take }) => ({
        at: steps[at].until === data ? at + 1 : at,
        take,
      }));
    };

    window.addEventListener('message', hear);
    return () => window.removeEventListener('message', hear);
  }, [steps]);

  return (
    <dialog
      ref={dialog}
      onClose={onLeave}
      aria-label='Lesson'
      className='bg-bg text-ink m-0 h-dvh max-h-none w-screen max-w-none flex-col open:flex'
    >
      <Coach
        at={at}
        onLeave={() => dialog.current?.close()}
        onRestart={() => setProgress(({ take }) => ({ at: 0, take: take + 1 }))}
        onSkip={skip}
        steps={steps}
      />
      <div className='min-h-0 grow px-0 sm:px-3 sm:pb-3'>
        <div
          ref={stage}
          className='size-full overflow-hidden shadow-[0_0_0_1px_#ffffff1a] sm:rounded-[14px]'
        >
          <iframe
            key={take}
            ref={frame}
            title='mikage, with a pretend agent'
            src={BASE + 'demo/index.html'}
            onLoad={() => frame.current?.focus()}
            style={{
              height: `${100 / scale}%`,
              transform: `scale(${scale})`,
              width: `${100 / scale}%`,
            }}
            className='max-w-none origin-top-left bg-black'
          />
        </div>
      </div>
    </dialog>
  );
}

export function Lesson({ steps, title }: { steps: Step[]; title: string }) {
  const source = useSource();
  const [open, setOpen] = useState(false);
  const live = source === 'app';

  return (
    <>
      <ol className={live ? 'lg:hidden' : undefined}>
        {steps.map((step) => (
          <li key={step.html} dangerouslySetInnerHTML={{ __html: step.html }} />
        ))}
      </ol>
      {live && (
        <p className='lg:hidden'>
          On a wider screen, you can try this in the real app.
        </p>
      )}
      {live && (
        <div className='hidden lg:block'>
          <button
            type='button'
            onClick={() => setOpen(true)}
            className='group relative mt-10 flex aspect-[16/10] w-full items-center justify-center overflow-hidden rounded-[14px] bg-black shadow-[0_0_0_1px_#ffffff1a]'
          >
            <img
              src={BASE + 'media/live.png'}
              alt=''
              className='absolute inset-0 size-full object-cover object-top opacity-40 transition-opacity group-hover:opacity-30'
            />
            <span className='relative flex flex-col items-center gap-5'>
              <span className='transition-transform duration-300 group-hover:-translate-y-1.5'>
                <Ghost size={72} follow />
              </span>
              <span className='bg-ink rounded-xl px-[22px] py-3.5 text-[15px] font-[560] text-black shadow-[0_20px_60px_#000]'>
                Try it yourself
              </span>
            </span>
            <span className='sr-only'>{title}, in the real app</span>
          </button>
          <p className='!mt-4 !text-[14px] !text-[var(--color-ink-3)]'>
            {steps.length - 1} steps in the real app, with a pretend agent.
            Nothing to install.
          </p>
        </div>
      )}
      {open &&
        createPortal(
          <Live onLeave={() => setOpen(false)} steps={steps} />,
          document.body
        )}
    </>
  );
}
