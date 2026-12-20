import type { ReactNode } from 'react';

export function Label({
  children,
  className = '',
}: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <span
      className={`text-ink-3 font-mono text-[13px] tracking-[0.08em] uppercase ${className}`}
    >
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
          className='border-line-strong bg-raised text-soft inline-flex h-[22px] min-w-[22px] items-center justify-center rounded border px-1.5 font-mono text-[12px]'
        >
          {key}
        </kbd>
      ))}
    </span>
  );
}

export function Tag({
  children,
  name = false,
}: {
  children: ReactNode;
  name?: boolean;
}) {
  return (
    <span
      className={`bg-tag text-ink-2 shrink-0 rounded-[2px] px-[7px] py-[3px] font-mono ${name ? 'text-[12px]' : 'text-[11px] tracking-[0.08em] uppercase'}`}
    >
      {children}
    </span>
  );
}
