import { Ghost } from './ghost';

export function Footer() {
  return (
    <footer className='mt-20 pb-6 sm:mt-32 sm:pb-10'>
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
    </footer>
  );
}
