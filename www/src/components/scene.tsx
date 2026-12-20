import { useEffect, useState } from 'react';

import { Ghost } from './ghost';

type Status = 'new' | 'working' | 'needs' | 'done' | 'settled';

type Row = {
  agent: string;
  branch: string;
  status: Status;
  title: string;
};

const ROWS: Row[] = [
  {
    agent: 'claude-code',
    branch: 'mikage/01a2f3',
    status: 'new',
    title: 'Fix flaky reconnect test',
  },
  {
    agent: 'codex',
    branch: 'mikage/01a2f4',
    status: 'new',
    title: 'Add dark mode toggle',
  },
  {
    agent: 'pi',
    branch: 'mikage/01a2f5',
    status: 'new',
    title: 'Port sidebar to SplitView',
  },
];

const STATUS: Record<Status, string> = {
  done: 'Done',
  needs: 'Needs you',
  new: 'New',
  settled: 'Settled',
  working: 'Working',
};

function Dot({ status }: { status: Status }) {
  if (status === 'working') {
    return (
      <span className='border-ink-3 border-t-ink animate-spin-slow size-3 rounded-full border-[1.5px]' />
    );
  }

  const color =
    status === 'needs'
      ? 'bg-cheek shadow-[0_0_10px_#ff8fa3]'
      : status === 'done'
        ? 'bg-add'
        : 'bg-ink-3';

  return <span className={`size-2 rounded-full ${color}`} />;
}

function statuses(step: number, tick: number): Status[] {
  if (step <= 1) return ['new', 'new', 'new'];
  if (step === 2) {
    return tick % 2 === 0
      ? ['working', 'working', 'working']
      : ['needs', 'working', 'done'];
  }
  return ['done', 'working', 'settled'];
}

export function Scene({ step }: { step: number }) {
  const [tick, setTick] = useState(0);

  useEffect(() => {
    const id = window.setInterval(() => setTick((tick) => tick + 1), 1800);
    return () => window.clearInterval(id);
  }, []);

  const current = statuses(step, tick);

  const rows = ROWS.map((row, index) => ({ ...row, status: current[index] }));

  const open = rows.filter((row) => row.status !== 'settled');

  const settled = rows.filter((row) => row.status === 'settled');

  return (
    <div className='border-line grid h-[340px] grid-cols-[220px_1fr] overflow-hidden rounded-lg border bg-black text-left'>
      <div className='border-line flex flex-col border-r bg-[#040404] p-2'>
        <div className='text-ink-2 flex items-center gap-2 px-2 py-2 font-mono text-[12px]'>
          <Ghost size={14} />
          acme/web
        </div>
        {step >= 1 &&
          open.map((row, index) => (
            <div
              key={row.title}
              className='rise hover:bg-ink/5 rounded-md px-2.5 py-2 transition-colors'
              style={{ animationDelay: `${index * 90}ms` }}
            >
              <div className='text-ink truncate text-[13px] font-medium'>
                {row.title}
              </div>
              <div className='text-ink-3 mt-1 flex items-center gap-2 text-[11px]'>
                <Dot status={row.status} />
                {row.status === 'new' ? row.agent : STATUS[row.status]}
              </div>
            </div>
          ))}
        {settled.length > 0 && (
          <div className='border-line text-ink-3 mt-auto flex justify-between border-t px-2.5 pt-2 font-mono text-[11px]'>
            <span>Settled</span>
            <span>{settled.length}</span>
          </div>
        )}
      </div>

      <div className='flex flex-col justify-center gap-3 p-6 font-mono text-[12px]'>
        {step === 0 && (
          <div className='rise space-y-3'>
            <div className='border-line-strong text-ink-2 rounded-md border px-3 py-2'>
              ~/src/acme/web
              <span className='bg-ink ml-0.5 inline-block h-3.5 w-px animate-pulse align-middle' />
            </div>
            <div className='text-ink-3'>git repository · main</div>
          </div>
        )}
        {step === 1 && (
          <div className='rise text-ink-2 space-y-2'>
            {ROWS.map((row) => (
              <div key={row.branch} className='flex items-center gap-3'>
                <span className='text-ink-3'>└─</span>
                <span className='text-ink'>{row.branch}</span>
                <span className='text-ink-3'>{row.agent}</span>
              </div>
            ))}
          </div>
        )}
        {step === 2 && (
          <div className='space-y-3'>
            {current[0] === 'needs' ? (
              <div className='rise border-cheek/40 bg-cheek/5 rounded-lg border p-3'>
                <div className='text-cheek'>claude-code needs you</div>
                <div className='text-ink mt-1'>Edit test/reconnect.rs?</div>
                <div className='mt-3 flex gap-2'>
                  <span className='bg-ink rounded px-2 py-0.5 text-black'>
                    Allow
                  </span>
                  <span className='border-line-strong text-ink-2 rounded border px-2 py-0.5'>
                    Always
                  </span>
                  <span className='text-ink-3 px-2 py-0.5'>Decline</span>
                </div>
              </div>
            ) : (
              <div className='text-ink-3 rise'>3 agents working…</div>
            )}
          </div>
        )}
        {step === 3 && (
          <div className='rise space-y-2'>
            <div className='text-ink'>test/reconnect.rs</div>
            <div className='bg-add/10 text-add rounded px-2 py-1'>
              + let backoff = Backoff::new(RETRY);
            </div>
            <div className='bg-del/10 text-del rounded px-2 py-1'>
              - sleep(Duration::from_millis(100));
            </div>
            <div className='text-ink-3 pt-1'>
              <span className='text-add'>+42</span>{' '}
              <span className='text-del'>−7</span> · Uncommitted
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
