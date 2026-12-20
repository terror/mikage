import { forwardRef, useEffect, useState } from 'react';

type Source = 'app' | 'video' | 'none';

const BASE = import.meta.env.BASE_URL;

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
      </div>
    </section>
  );
});
