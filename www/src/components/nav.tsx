import { Ghost } from './ghost';

const LINKS = [
  ['Demo', '#demo'],
  ['How it works', '#how'],
  ['Features', '#features'],
  ['Install', '#install'],
];

export function Nav() {
  return (
    <nav className='sticky top-0 z-20 bg-black/85 backdrop-blur-md'>
      <div className='mx-auto flex h-14 max-w-[1120px] items-center justify-between gap-6 px-6'>
        <a href='#top' className='flex items-center gap-2.5'>
          <Ghost size={20} />
          <span className='font-mono text-[15px] font-bold'>mikage</span>
        </a>
        <div className='text-ink-2 flex items-center gap-7 font-mono text-[13px]'>
          {LINKS.map(([label, href]) => (
            <a
              key={href}
              href={href}
              className='hover:text-ink hidden transition-colors md:inline'
            >
              {label}
            </a>
          ))}
          <a
            href='https://github.com/terror/mikage'
            className='border-line-strong text-ink hover:bg-raised flex items-center gap-2 rounded-lg border px-2.5 py-1.5 transition-colors'
          >
            GitHub <span className='text-ink-3'>↗</span>
          </a>
        </div>
      </div>
    </nav>
  );
}
