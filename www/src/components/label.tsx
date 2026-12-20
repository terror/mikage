import type { ReactNode } from 'react';

export function Label({ children }: { children: ReactNode }) {
  return (
    <span className='text-ink-3 font-mono text-[13px] tracking-[0.06em] uppercase'>
      {children}
    </span>
  );
}

export function Keys({ keys }: { keys: string[] }) {
  return (
    <span className='inline-flex gap-1'>
      {keys.map((key) => (
        <kbd
          key={key}
          className='border-line-strong bg-raised text-ink-2 inline-flex h-5 min-w-5 items-center justify-center rounded border px-1 font-mono text-[11px]'
        >
          {key}
        </kbd>
      ))}
    </span>
  );
}
