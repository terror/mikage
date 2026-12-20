import { Ghost } from './ghost';

type Status = 'new' | 'working' | 'needs' | 'answer';

const THREADS = [
  {
    agent: 'claude-code',
    branch: 'mikage/01a2f3',
    title: 'Fix flaky reconnect test',
  },
  { agent: 'codex', branch: 'mikage/01a2f4', title: 'Add dark mode toggle' },
  { agent: 'pi', branch: 'mikage/01a2f5', title: 'Port sidebar to SplitView' },
];

const PLANS: [Status, string][][] = [
  [],
  [
    ['new', 'claude-code'],
    ['new', 'codex'],
    ['new', 'pi'],
  ],
  [
    ['needs', 'Waiting for you'],
    ['working', 'Working · 2:14'],
    ['answer', 'New answer'],
  ],
  [
    ['answer', 'New answer'],
    ['working', 'Working · 6:02'],
  ],
];

function Dot({ status }: { status: Status }) {
  if (status === 'working') {
    return (
      <span className='animate-spin-slow size-2 rounded-full border-[1.5px] border-[#5c5c5c] border-t-[#f2f2ef]' />
    );
  }

  if (status === 'needs') {
    return (
      <span className='bg-cheek size-2 rounded-full shadow-[0_0_10px_#ff8fa3]' />
    );
  }

  if (status === 'answer') {
    return <span className='bg-ink size-2 rounded-full' />;
  }

  return <span className='size-2 rounded-full bg-[#5c5c5c]' />;
}

export function Scene({ step }: { step: number }) {
  const rows = PLANS[step].map(([status, meta], index) => ({
    ...THREADS[index],
    meta,
    status,
  }));

  return (
    <div className='border-line grid h-[360px] overflow-hidden rounded-[10px] border bg-black text-left sm:grid-cols-[230px_minmax(0,1fr)]'>
      <div className='border-line hidden flex-col border-r bg-[#040404] p-2 sm:flex'>
        <div className='text-ink-2 flex items-center gap-2 p-2 font-mono text-[12px]'>
          <Ghost size={14} />
          acme/web
        </div>
        {rows.map((row, index) => (
          <div
            key={row.title}
            className={`rise rounded-md px-2.5 py-2 ${row.status === 'needs' ? 'bg-ink/8' : ''}`}
            style={{ animationDelay: `${index * 90}ms` }}
          >
            <div className='truncate text-[13px] font-medium'>{row.title}</div>
            <div className='text-ink-3 mt-1 flex items-center gap-2 text-[11px]'>
              <Dot status={row.status} />
              {row.meta}
            </div>
          </div>
        ))}
        <div className='border-line text-ink-3 mt-auto flex justify-between border-t px-2.5 pt-2 pb-0.5 font-mono text-[11px]'>
          <span>Settled</span>
          <span>{step === 3 ? 1 : 0}</span>
        </div>
      </div>

      <div
        key={step}
        className='rise flex flex-col justify-center gap-2.5 p-6 font-mono text-[12px]'
      >
        {step === 0 && (
          <>
            <div className='border-line-strong text-ink-2 rounded-md border px-3 py-2'>
              ~/src/acme/web
              <span className='bg-ink ml-0.5 inline-block h-[13px] w-px animate-pulse align-middle' />
            </div>
            <div className='text-ink-3'>git repository · main</div>
          </>
        )}
        {step === 1 && (
          <div className='text-ink-2 leading-8'>
            {THREADS.map((thread) => (
              <div key={thread.branch}>
                └─ <span className='text-ink'>{thread.branch}</span>{' '}
                {thread.agent}
              </div>
            ))}
          </div>
        )}
        {step === 2 && (
          <div className='border-cheek/40 bg-cheek/5 rounded-[10px] border p-3.5'>
            <div className='text-cheek'>Waiting for you · 0:34</div>
            <div className='text-ink mt-1.5'>
              Run cargo test -p mikage-server --test reconnect
            </div>
            <div className='mt-3.5 flex flex-wrap items-center gap-2'>
              <span className='bg-ink rounded-md px-2.5 py-1 text-black'>
                Allow once
              </span>
              <span className='border-line-strong text-soft rounded-md border px-2.5 py-1'>
                Always allow
              </span>
              <span className='text-ink-3 px-1.5 py-1'>Reject</span>
            </div>
          </div>
        )}
        {step === 3 && (
          <>
            <div className='text-ink'>tests/reconnect.rs</div>
            <div className='rounded bg-white/7 px-2 py-1'>
              + let backoff = Backoff::new(RETRY);
            </div>
            <div className='text-ink-3 rounded bg-white/[0.025] px-2 py-1'>
              − sleep(Duration::from_millis(100));
            </div>
            <div className='text-ink-3 pt-1'>
              <span className='text-ink'>+42</span> −7 · Uncommitted
            </div>
          </>
        )}
      </div>
    </div>
  );
}
