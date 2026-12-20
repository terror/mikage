import { useEffect, useRef, useState } from 'react';

import { STEPS, step as move } from '../lib/steps';
import { Keys, Label } from './label';
import { Scene } from './scene';

export function How() {
  const [step, setStep] = useState(0);
  const ref = useRef<HTMLElement>(null);

  useEffect(() => {
    const down = (event: KeyboardEvent) => {
      const rect = ref.current?.getBoundingClientRect();
      const visible =
        rect && rect.top < window.innerHeight * 0.6 && rect.bottom > 0;
      if (!visible) return;
      if (event.key === 'ArrowRight') setStep((step) => move(step, 1));
      if (event.key === 'ArrowLeft') setStep((step) => move(step, -1));
    };

    window.addEventListener('keydown', down);
    return () => window.removeEventListener('keydown', down);
  }, []);

  const current = STEPS[step];

  return (
    <section
      id='how'
      ref={ref}
      className='mx-auto max-w-6xl scroll-mt-20 px-6 pt-28'
    >
      <div className='border-line overflow-hidden rounded-xl border'>
        <div className='border-line flex items-center justify-between border-b px-5 py-3'>
          <Label>How it works</Label>
          <div className='flex items-center gap-1.5'>
            {STEPS.map((_, index) => (
              <button
                key={index}
                type='button'
                aria-label={`Step ${index + 1}`}
                onClick={() => setStep(index)}
                className={`size-2.5 border transition-colors ${index === step ? 'bg-ink border-ink' : 'border-line-strong hover:border-ink-2'}`}
              />
            ))}
          </div>
        </div>

        <div className='grid gap-0 md:grid-cols-[1fr_1.2fr]'>
          <div className='border-line flex flex-col justify-between border-b p-8 md:border-r md:border-b-0'>
            <div key={step} className='rise'>
              <div className='text-ink-3 font-mono text-[13px]'>
                {String(step + 1).padStart(2, '0')} /{' '}
                {String(STEPS.length).padStart(2, '0')}
              </div>
              <h2 className='mt-4 text-[32px] font-[540] tracking-[-0.04em]'>
                {current.title}
              </h2>
              <p className='text-ink-2 mt-4 font-mono text-[16px] leading-[1.75]'>
                {current.body}{' '}
                <strong className='text-ink'>{current.emphasis}</strong>
              </p>
            </div>
            <div className='mt-10 flex items-center justify-between'>
              <span className='text-ink-3 flex items-center gap-2 font-mono text-[12px]'>
                <Keys keys={['←', '→']} /> Switch steps
              </span>
              <div className='flex gap-2'>
                <button
                  type='button'
                  onClick={() => setStep((step) => move(step, -1))}
                  disabled={step === 0}
                  className='border-line-strong hover:bg-raised rounded-full border px-3 py-1 font-mono text-[13px] disabled:opacity-30'
                >
                  ←
                </button>
                <button
                  type='button'
                  onClick={() => setStep((step) => move(step, 1))}
                  disabled={step === STEPS.length - 1}
                  className='border-line-strong hover:bg-raised rounded-full border px-3 py-1 font-mono text-[13px] disabled:opacity-30'
                >
                  →
                </button>
              </div>
            </div>
          </div>
          <div className='p-6'>
            <Scene step={step} />
          </div>
        </div>
      </div>
    </section>
  );
}
