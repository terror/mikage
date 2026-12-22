import { BASE } from '../lib/source';
import { Ghost } from './ghost';

export function Nav({ current }: { current?: 'changelog' | 'docs' }) {
  return (
    <nav className='sticky top-0 z-20 bg-black/85 backdrop-blur-md'>
      <div className='mx-auto flex h-14 max-w-[1120px] items-center justify-between gap-6 px-6'>
        <a href={`${BASE}#top`} className='flex items-center gap-2.5'>
          <Ghost size={20} />
          <span className='font-mono text-[15px] font-bold max-[419px]:sr-only'>
            mikage
          </span>
        </a>
        <div className='text-ink-2 flex items-center gap-4 font-mono text-[13px] sm:gap-7'>
          <a
            href={`${BASE}docs/`}
            aria-current={current === 'docs' ? 'page' : undefined}
            className='hover:text-ink aria-[current]:text-ink transition-colors'
          >
            Documentation
          </a>
          <a
            href={`${BASE}changelog/`}
            aria-current={current === 'changelog' ? 'page' : undefined}
            className='hover:text-ink aria-[current]:text-ink transition-colors'
          >
            Changelog
          </a>
          <a
            href='https://github.com/terror/mikage'
            className='text-ink-2 hover:text-ink flex items-center gap-2 font-mono text-[13px] transition-colors'
          >
            GitHub <span className='text-ink-3 hidden sm:inline'>↗</span>
          </a>
        </div>
      </div>
    </nav>
  );
}
