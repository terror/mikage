import { Label, Tag } from './label';

const FEATURES = [
  {
    tag: 'Inbox',
    title: 'Now',
    body: 'One inbox across every project, sorted by who needs you.',
  },
  {
    tag: 'Git',
    title: 'Worktrees by default',
    body: 'Each thread gets mikage/<id>, so three agents can edit one repo.',
  },
  {
    tag: 'You',
    title: 'Approvals in place',
    body: 'Allow once, always allow or reject, from the composer or the keyboard.',
  },
  {
    tag: 'Diff',
    title: 'The diff panel',
    body: 'Changes per worktree with +12 −3 counts. Open in Zed in one click.',
  },
  {
    tag: 'Keys',
    title: '⌘K for everything',
    body: 'Threads, projects, harnesses and actions in one palette.',
  },
  {
    tag: 'Calm',
    title: 'The Settled shelf',
    body: 'Done with a thread? Settle it. It leaves the list, never the log.',
  },
  {
    tag: 'MCP',
    title: 'Agents delegate',
    body: 'Agents start threads, message them and wait on them over MCP.',
  },
  {
    tag: 'Native',
    title: 'Rust to the pixels',
    body: 'Server, protocol and app in Rust, drawn by Rune. Zero work at rest.',
  },
];

export function Features() {
  return (
    <section
      id='features'
      className='mx-auto max-w-[1120px] scroll-mt-20 px-5 pt-20 sm:px-6 sm:pt-32'
    >
      <div className='flex flex-wrap items-end justify-between gap-6'>
        <h2 className='max-w-[640px] text-[36px] leading-[1.05] font-[540] tracking-[-0.05em] sm:text-[54px] sm:leading-[1.02] sm:tracking-[-0.055em]'>
          Built for the hour you are not watching.
        </h2>
        <Label className='hidden sm:inline'>What you get</Label>
      </div>
      <div className='border-line mt-6 grid overflow-hidden rounded-[14px] border sm:mt-8 md:grid-cols-2'>
        {FEATURES.map((feature) => (
          <div
            key={feature.title}
            className='border-line -mr-px -mb-px flex items-start justify-between gap-5 border-r border-b p-4 sm:px-6 sm:py-[22px]'
          >
            <div>
              <h3 className='font-mono text-[15px] sm:text-[16px]'>
                {feature.title}
              </h3>
              <p className='text-ink-2 mt-1 font-mono text-[13px] leading-[1.55] sm:mt-1.5 sm:text-[14px] sm:leading-[1.6]'>
                {feature.body}
              </p>
            </div>
            <Tag>{feature.tag}</Tag>
          </div>
        ))}
      </div>
    </section>
  );
}
