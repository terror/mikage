export type Step = {
  body: string;
  emphasis: string;
  title: string;
};

export const STEPS: Step[] = [
  {
    title: 'Open a project',
    body: 'Point mikage at a git repository.',
    emphasis: 'That is the whole setup.',
  },
  {
    title: 'Start threads',
    body: 'Each thread runs one agent in',
    emphasis: 'its own git worktree, on its own branch.',
  },
  {
    title: 'Look away',
    body: 'Agents work in parallel. The sidebar sorts by',
    emphasis: 'whoever needs you next.',
  },
  {
    title: 'Review and settle',
    body: 'Read the diff, answer, or',
    emphasis: 'settle the thread and move on.',
  },
];

export const step = (current: number, delta: number) =>
  Math.min(STEPS.length - 1, Math.max(0, current + delta));
