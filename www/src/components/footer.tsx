import { Ghost } from './ghost';

export function Footer() {
  return (
    <footer className='mt-20 overflow-hidden sm:mt-32'>
      <div className='text-ink-3 mx-auto flex max-w-[1120px] flex-wrap items-center justify-between gap-4 px-5 py-6 font-mono text-[12px] sm:px-6 sm:py-7'>
        <span className='flex items-center gap-2.5'>
          <Ghost size={16} awake={false} />
          mikage
        </span>
        <span className='flex gap-6'>
          <a
            href='#demo'
            className='hover:text-ink hidden transition-colors sm:inline'
          >
            Demo
          </a>
          <a
            href='https://github.com/terror/mikage'
            className='hover:text-ink transition-colors'
          >
            GitHub ↗
          </a>
          <span className='hidden sm:inline'>CC0 · public domain</span>
        </span>
      </div>
      <div
        aria-hidden='true'
        className='mx-auto h-[84px] max-w-[1120px] px-5 text-[112px] leading-[0.78] font-semibold tracking-[-0.07em] whitespace-nowrap text-[#0f0f0f] select-none sm:h-[200px] sm:px-6 sm:text-[260px]'
      >
        mikage
      </div>
    </footer>
  );
}
