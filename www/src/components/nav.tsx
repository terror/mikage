import { BASE } from '../lib/source';
import { Ghost } from './ghost';

export function Nav({ current }: { current?: 'changelog' }) {
  return (
    <nav className='sticky top-0 z-20 bg-black/85 backdrop-blur-md'>
      <div className='mx-auto flex h-14 max-w-[1120px] items-center justify-between gap-6 px-6'>
        <a href={`${BASE}#top`} className='flex items-center gap-2.5'>
          <Ghost size={20} />
          <span className='font-mono text-[15px] font-bold'>mikage</span>
        </a>
        <div className='text-ink-2 flex items-center gap-7 font-mono text-[13px]'>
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
            GitHub <span className='text-ink-3'>↗</span>
          </a>
        </div>
      </div>
    </nav>
  );
}
