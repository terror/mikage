import { type PointerEvent, forwardRef } from 'react';

import { BASE, type Source } from '../lib/source';

const LIGHTS = [
  [20, '#ff5f57'],
  [43, '#febc2e'],
  [66, '#28c840'],
] as const;

function Lights() {
  return LIGHTS.map(([x, color]) => (
    <span
      key={color}
      aria-hidden='true'
      className='absolute hidden aspect-square rounded-full sm:block'
      style={{
        backgroundColor: color,
        left: `${(x / 1440) * 100}%`,
        top: `${(19 / 900) * 100}%`,
        width: `${(14 / 1440) * 100}%`,
      }}
    />
  ));
}

function shine({ clientX, clientY, currentTarget }: PointerEvent<HTMLElement>) {
  const { left, top } = currentTarget.getBoundingClientRect();
  currentTarget.style.setProperty('--light-x', `${clientX - left}px`);
  currentTarget.style.setProperty('--light-y', `${clientY - top}px`);
}

function rest({ currentTarget }: PointerEvent<HTMLElement>) {
  currentTarget.style.removeProperty('--light-x');
  currentTarget.style.removeProperty('--light-y');
}

export const Demo = forwardRef<
  HTMLIFrameElement,
  { source: Source; started: boolean; onStart: () => void }
>(function Demo({ source, started, onStart }, ref) {
  return (
    <section
      id='demo'
      className='mx-auto max-w-[1280px] scroll-mt-20 px-3 pb-24 sm:px-6 sm:pb-32'
    >
      <div
        className={`relative w-full overflow-hidden rounded-[10px] bg-black shadow-[0_0_0_1px_#ffffff1a,0_60px_140px_-40px_#000] sm:aspect-[16/10] sm:rounded-[14px] ${source === 'app' ? 'h-[calc(100svh-6rem)] max-h-[860px] sm:h-auto sm:max-h-none' : 'aspect-[16/10]'}`}
      >
        {source === 'app' && started && (
          <iframe
            ref={ref}
            title='mikage live demo'
            src={BASE + 'demo/index.html'}
            className='absolute inset-0 size-full'
          />
        )}
        {source === 'video' && (
          <video
            src={BASE + 'media/demo.mp4'}
            poster={BASE + 'media/demo.png'}
            autoPlay
            muted
            loop
            playsInline
            className='absolute inset-0 size-full object-cover'
          />
        )}
        {source !== 'video' && !(source === 'app' && started) && (
          <button
            type='button'
            onClick={onStart}
            onPointerMove={shine}
            onPointerLeave={rest}
            disabled={source !== 'app'}
            className='lit absolute inset-0 flex items-center justify-center'
          >
            <picture>
              {source === 'app' && (
                <source
                  media='(max-width: 639px)'
                  srcSet={BASE + 'media/live-mobile.png'}
                />
              )}
              <img
                src={
                  BASE +
                  (source === 'app' ? 'media/live.png' : 'media/demo.png')
                }
                alt='The mikage app: a sidebar of threads, a conversation and the changes panel'
                className='absolute inset-0 size-full object-cover object-top'
              />
            </picture>
            <span aria-hidden='true' className='light absolute inset-0' />
            {source === 'app' && (
              <span className='bg-ink relative flex items-center gap-3 rounded-xl px-[22px] py-3.5 font-mono text-[14px] font-bold text-black shadow-[0_20px_60px_#000]'>
                ▶ Start the app
              </span>
            )}
          </button>
        )}
        {!(source === 'app' && started) && <Lights />}
      </div>
    </section>
  );
});
