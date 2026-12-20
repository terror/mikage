import { Ghost } from './ghost';

const LINKS = [
  ['Demo', '#demo'],
  ['How it works', '#how'],
  ['Install', '#install'],
  ['GitHub', 'https://github.com/terror/mikage'],
];

export function Nav() {
  return (
    <nav className='border-line bg-bg/80 sticky top-0 z-20 border-b backdrop-blur'>
      <div className='mx-auto flex h-14 max-w-6xl items-center justify-between px-6'>
        <a href='#' className='flex items-center gap-2.5'>
          <Ghost size={20} />
          <span className='font-mono text-[14px] font-bold tracking-[0.12em] uppercase'>
            mikage
          </span>
        </a>
        <div className='text-ink-2 flex gap-6 font-mono text-[13px]'>
          {LINKS.map(([label, href]) => (
            <a
              key={href}
              href={href}
              className='hover:text-ink transition-colors'
            >
              {label}
            </a>
          ))}
        </div>
      </div>
    </nav>
  );
}
