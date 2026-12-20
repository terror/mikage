import { forwardRef, useEffect, useState } from 'react';

type Source = 'app' | 'video' | 'none';

const BASE = import.meta.env.BASE_URL;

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
      className='absolute aspect-square rounded-full'
      style={{
        backgroundColor: color,
        left: `${(x / 1440) * 100}%`,
        top: `${(19 / 900) * 100}%`,
        width: `${(14 / 1440) * 100}%`,
      }}
    />
  ));
}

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
    <section
      id='demo'
      className='mx-auto max-w-[1280px] scroll-mt-20 px-3 pb-24 sm:px-6 sm:pb-32'
    >
      <div className='relative aspect-[16/10] w-full overflow-hidden rounded-[10px] bg-black shadow-[0_0_0_1px_#ffffff1a,0_60px_140px_-40px_#000] sm:rounded-[14px]'>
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
        {source === 'video' && <Lights />}
        {source !== 'video' && !(source === 'app' && started) && (
          <button
            type='button'
            onClick={onStart}
            disabled={source !== 'app'}
            className='group absolute inset-0 flex items-center justify-center'
          >
            <img
              src={BASE + 'media/demo.png'}
              alt='The mikage app: a sidebar of threads, a conversation and the changes panel'
              className='absolute inset-0 size-full object-cover opacity-55 transition-opacity group-hover:opacity-45'
            />
            {source === 'app' && (
              <span className='bg-ink relative flex items-center gap-3 rounded-xl px-[22px] py-3.5 font-mono text-[14px] font-bold text-black shadow-[0_20px_60px_#000]'>
                ▶ Start the app
              </span>
            )}
          </button>
        )}
      </div>
    </section>
  );
});
