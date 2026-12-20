import { Label } from './label';

const FEATURES = [
  {
    tag: 'Inbox',
    title: 'One list, sorted by you',
    body: 'Threads from every project in one list, newest first, with a live timer on whatever is working or waiting. Settle the ones you are done with.',
  },
  {
    tag: 'Git',
    title: 'Worktrees by default',
    body: 'Every thread gets its own git worktree on mikage/<id>, so three agents can edit the same repository without stepping on each other.',
  },
  {
    tag: 'Agents',
    title: 'Bring your agents',
    body: 'Claude Code, Codex and pi work out of the box. Any agent that speaks the Agent Client Protocol is a few lines of TOML away.',
  },
  {
    tag: 'MCP',
    title: 'Agents delegate',
    body: 'Agents can start other threads, message them and wait on them through mikage’s MCP tools. The parent wakes up when the work is done.',
  },
  {
    tag: 'Log',
    title: 'Nothing lives in the window',
    body: 'Every change is an event in an append-only log on a local server. Close the window and your agents keep going; open it and you are caught up.',
  },
  {
    tag: 'Native',
    title: 'Rust to the pixels',
    body: 'The server, the protocol and the app are Rust. The app is drawn with Rune on the GPU and does zero work at rest.',
  },
];

export function Features() {
  return (
    <section className='mx-auto max-w-6xl px-6 pt-28'>
      <Label>What you get</Label>
      <div className='border-line mt-5 grid overflow-hidden rounded-xl border sm:grid-cols-2 lg:grid-cols-3'>
        {FEATURES.map((feature) => (
          <div
            key={feature.title}
            className='border-line group hover:bg-panel -mr-px -mb-px border-r border-b p-7 transition-colors'
          >
            <span className='border-line-strong text-ink-2 group-hover:border-cheek group-hover:text-cheek rounded border px-1.5 py-0.5 font-mono text-[11px] tracking-[0.06em] uppercase transition-colors'>
              {feature.tag}
            </span>
            <h3 className='mt-5 text-[19px] font-[560] tracking-[-0.02em]'>
              {feature.title}
            </h3>
            <p className='text-ink-2 mt-2.5 text-[15px] leading-[1.65]'>
              {feature.body}
            </p>
          </div>
        ))}
      </div>
    </section>
  );
}
