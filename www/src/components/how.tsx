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
      className='mx-auto max-w-[1120px] scroll-mt-20 px-5 pt-20 sm:px-6 sm:pt-32'
    >
      <div className='border-line overflow-hidden rounded-[14px] border'>
        <div className='border-line flex items-center justify-between border-b px-4 py-3 sm:px-5 sm:py-3.5'>
          <Label>How it works</Label>
          <div className='flex items-center gap-1.5'>
            {STEPS.map((item, index) => (
              <button
                key={item.title}
                type='button'
                aria-label={item.title}
                onClick={() => setStep(index)}
                className={`size-2.5 border transition-colors ${index === step ? 'bg-ink border-ink' : 'border-line-strong hover:border-ink-2'}`}
              />
            ))}
          </div>
        </div>

        <div className='grid md:grid-cols-[minmax(0,1fr)_minmax(0,1.25fr)]'>
          <div className='border-line flex flex-col justify-between gap-10 border-b px-4 py-6 sm:px-8 sm:py-9 md:border-r md:border-b-0'>
            <div key={step} className='rise'>
              <div className='text-ink-3 font-mono text-[13px]'>
                {String(step + 1).padStart(2, '0')} /{' '}
                {String(STEPS.length).padStart(2, '0')}
              </div>
              <h2 className='mt-3 text-[32px] leading-[1.05] font-[540] tracking-[-0.045em] sm:mt-4 sm:text-[40px]'>
                {current.title}
              </h2>
              <p className='text-ink-2 mt-3 font-mono text-[15px] leading-[1.7] sm:mt-[18px] sm:text-[16px] sm:leading-[1.75]'>
                {current.body}{' '}
                <strong className='text-ink'>{current.emphasis}</strong>
              </p>
            </div>
            <div className='flex items-center justify-between'>
              <span className='text-ink-3 hidden items-center gap-2 font-mono text-[12px] sm:flex'>
                <Keys keys={['←', '→']} /> Switch steps
              </span>
              <div className='flex w-full gap-2 font-mono text-[13px] sm:w-auto'>
                <button
                  type='button'
                  aria-label='Previous step'
                  onClick={() => setStep((step) => move(step, -1))}
                  disabled={step === 0}
                  className='border-line-strong hover:bg-raised h-11 flex-1 rounded-lg border disabled:opacity-30 sm:h-8 sm:w-9 sm:flex-none'
                >
                  ←
                </button>
                <button
                  type='button'
                  aria-label='Next step'
                  onClick={() => setStep((step) => move(step, 1))}
                  disabled={step === STEPS.length - 1}
                  className='border-line-strong hover:bg-raised h-11 flex-1 rounded-lg border disabled:opacity-30 sm:h-8 sm:w-9 sm:flex-none'
                >
                  →
                </button>
              </div>
            </div>
          </div>
          <div className='p-4 sm:p-6'>
            <Scene step={step} />
          </div>
        </div>
      </div>
    </section>
  );
}
