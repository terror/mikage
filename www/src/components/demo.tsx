import { forwardRef, useEffect, useState } from 'react';

import { Keys, Label } from './label';

type Source = 'app' | 'video' | 'none';

const BASE = import.meta.env.BASE_URL;

const HINTS: [string[], string][] = [
  [['⌘', 'K'], 'Palette'],
  [['⌘', '1–9'], 'Threads'],
  [['↵'], 'Send'],
  [['esc'], 'Stop'],
];

export const Demo = forwardRef<
  HTMLIFrameElement,
  { started: boolean; onStart: () => void }
>(function Demo({ started, onStart }, ref) {
  const [source, setSource] = useState<Source>('none');

  useEffect(() => {
    const probe = async (path: string, type: string) => {
      const response = await fetch(BASE + path).catch(() => null);
      return (
        response?.ok === true &&
        (response.headers.get('content-type') ?? '').startsWith(type)
      );
    };

    (async () => {
      if (await probe('demo/app.js', 'text/javascript')) {
        return setSource('app');
      }
      if (await probe('media/demo.mp4', 'video/')) setSource('video');
    })();
  }, []);

  return (
    <section id='demo' className='mx-auto max-w-6xl scroll-mt-20 px-6'>
      <div className='border-line bg-panel overflow-hidden rounded-xl border'>
        <div className='border-line flex items-center justify-between border-b px-5 py-3'>
          <div className='flex items-center gap-2.5'>
            <span className='bg-cheek size-2 animate-pulse rounded-full' />
            <Label>Live demo</Label>
          </div>
          <Label>
            {source === 'video'
              ? 'Recorded from the real app'
              : 'The real app, compiled to WebAssembly'}
          </Label>
        </div>

        <div className='relative aspect-[16/10] w-full bg-black'>
          {source === 'app' && started && (
            <iframe
              ref={ref}
              title='mikage live demo'
              src={BASE + 'demo/index.html'}
              className='absolute inset-0 size-full'
            />
          )}
          {source === 'app' && !started && (
            <button
              type='button'
              onClick={onStart}
              className='group absolute inset-0 flex items-center justify-center'
            >
              <img
                src={BASE + 'media/demo.png'}
                alt=''
                className='absolute inset-0 size-full object-cover opacity-60 transition-opacity group-hover:opacity-40'
              />
              <span className='bg-ink relative rounded-full px-5 py-2.5 font-mono text-[13px] font-bold text-black'>
                Start the app ▶
              </span>
            </button>
          )}
          {source === 'video' && (
            <video
              src={BASE + 'media/demo.mp4'}
              autoPlay
              muted
              loop
              playsInline
              className='absolute inset-0 size-full object-cover'
            />
          )}
        </div>

        <div className='border-line text-ink-3 flex flex-wrap items-center gap-x-6 gap-y-2 border-t px-5 py-3 font-mono text-[12px]'>
          {HINTS.map(([keys, label]) => (
            <span key={label} className='flex items-center gap-2'>
              <Keys keys={keys} />
              {label}
            </span>
          ))}
        </div>
      </div>
    </section>
  );
});
