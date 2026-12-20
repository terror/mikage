import { Ghost } from './ghost';

export function Footer() {
  return (
    <footer className='border-line mt-32 border-t'>
      <div className='text-ink-3 mx-auto flex max-w-6xl items-center justify-between px-6 py-8 font-mono text-[12px]'>
        <span className='flex items-center gap-2'>
          <Ghost size={16} awake={false} />
          mikage · 御影 · a reflection of your agents
        </span>
        <a
          href='https://github.com/terror/mikage'
          className='hover:text-ink transition-colors'
        >
          GitHub ↗
        </a>
      </div>
    </footer>
  );
}
