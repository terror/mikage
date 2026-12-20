const ITEMS = [
  'A native control plane for coding agents',
  'Written in Rust',
  'Drawn with Rune',
  'Every agent, one inbox',
  'Zero work at rest',
  'Agents keep running when you close the window',
];

export function Ticker() {
  const line = ITEMS.map((item) => item.toUpperCase()).join('  •  ') + '  •  ';

  return (
    <div className='border-line overflow-hidden border-b py-3'>
      <div className='animate-ticker text-ink-3 flex w-max font-mono text-[13px] tracking-[0.06em] whitespace-pre'>
        <span>{line}</span>
        <span aria-hidden='true'>{line}</span>
      </div>
    </div>
  );
}
