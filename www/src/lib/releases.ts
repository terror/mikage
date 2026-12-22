export type Change = { detail: string; title: string };

export type Release = {
  changes: Change[];
  date: string;
  summary: string;
  version: string;
};

export const RELEASES: Release[] = [
  {
    version: '0.2.0',
    date: '2026-12-21',
    summary: 'A small one, mostly tidying behind the scenes.',
    changes: [
      {
        title: 'A lighter download',
        detail: 'mikage is about 6 MB smaller to download on Mac and Linux.',
      },
    ],
  },
  {
    version: '0.1.0',
    date: '2026-12-21',
    summary: 'The first release. One app for all your coding agents.',
    changes: [
      {
        title: 'Your agents, side by side',
        detail:
          'Use Claude Code, Codex, Cursor, pi and more from one window. Each conversation can work in its own copy of your project, so agents stay out of each other’s way.',
      },
      {
        title: 'You have the final say',
        detail:
          'When an agent needs permission or has a question, answer it right in the conversation.',
      },
      {
        title: 'Know when you’re needed',
        detail:
          'The inbox shows who is working and who is waiting for you. If you’re in another app, you get a notification.',
      },
      {
        title: 'Keep talking while it works',
        detail:
          'Line up your next message, or step in and change direction. You can add images and files too.',
      },
      {
        title: 'Go back and try again',
        detail:
          'Return to an earlier message and take it from there. Your files can go back with you.',
      },
      {
        title: 'Explore another idea',
        detail:
          'Start a new conversation from any finished reply. The original stays as it was.',
      },
      {
        title: 'See what changed',
        detail:
          'Look over every edit an agent made, then save it and send it to GitHub without leaving the app.',
      },
      {
        title: 'Put work on a schedule',
        detail:
          'Have a request run later, or on a repeat, like a tidy-up every Monday morning.',
      },
      {
        title: 'Agents that work together',
        detail:
          'An agent can hand part of a job to another agent and get the result back.',
      },
      {
        title: 'Pick the right model',
        detail:
          'Choose which model each conversation uses and how hard it thinks.',
      },
      {
        title: 'Keep things tidy',
        detail:
          'Pin, rename, snooze or archive conversations, and search to find them again.',
      },
      {
        title: 'Pick up where you left off',
        detail:
          'Conversations are saved as you go, so they’re still there after a restart.',
      },
    ],
  },
];
