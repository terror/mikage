export type Change = { detail: string; title: string };

export type Release = {
  changes: Change[];
  date: string;
  summary: string;
  version: string;
};

export const RELEASES: Release[] = [
  {
    version: '0.7.0',
    date: '2026-12-24',
    summary:
      'Update mikage without leaving it, get more out of side chats, and stop losing what you typed.',
    changes: [
      {
        title: 'Update from inside mikage',
        detail:
          'On a Mac, press Update on the About page. mikage downloads the new version, makes sure it really came from us, and restarts when you say so. You need to get this version yourself; later ones can install this way. If you use Homebrew, keep updating with that.',
      },
      {
        title: 'More from a side chat',
        detail:
          'Paste a picture into a side chat, or type /model there to change its model without touching the main conversation. Answering a question or pressing Retry in a side chat no longer goes to the main conversation.',
      },
      {
        title: 'Details from the start',
        detail:
          'A conversation’s branch, changes and pull request now show at the normal window size, without making the window wider first.',
      },
      {
        title: 'Stay where you are',
        detail:
          'When something slow finishes, like opening a copy of a conversation, mikage no longer pulls you away from what you’ve moved on to.',
      },
      {
        title: 'Nothing you typed goes missing',
        detail:
          'A commit message, a snooze date or a new name is still there if you get interrupted or something is refused. Your settings and unsent messages survive a crash or a full disk.',
      },
      {
        title: 'Agents keep to their own work',
        detail:
          'An agent can only tidy away or copy its own conversation and the ones it started, unless you gave it full access. While it’s only planning, it can’t have mikage commit or push.',
      },
      {
        title: 'Private values stay private',
        detail:
          'When an agent looks at your settings, it sees which passwords and keys are set, but not what they are.',
      },
      {
        title: 'Agents that hang let go',
        detail:
          'A conversation no longer gets stuck behind an agent that quit or stopped listening. mikage ends it, so your next message can run.',
      },
      {
        title: 'At home in a small window',
        detail:
          'Send and Stop are always in reach, the list of models fits, and the button that hides the sidebar is no longer cut off.',
      },
      {
        title: 'Fewer snags',
        detail:
          'Buttons that can’t work right now are dimmed instead of failing when pressed. If mikage can’t check for a new version, it says so and lets you try again.',
      },
    ],
  },
  {
    version: '0.6.0',
    date: '2026-12-23',
    summary:
      'Review and ship changes, read any file, and keep a long list of conversations in order, all without leaving mikage.',
    changes: [
      {
        title: 'Review before you commit',
        detail:
          'Pick which files go into a commit and read or write its message first. Pull and Push have their own buttons, and a branch shows how far it’s ahead or behind.',
      },
      {
        title: 'Pull requests and branches',
        detail:
          'A conversation’s details show its pull request: open or merged, whether its checks pass, and whether it’s approved. Create a branch or switch to another from the same place.',
      },
      {
        title: 'Find your way',
        detail:
          'Press ⌘P to go to any file and read it beside the conversation, and ⌘F to search what the terminal printed. File names in replies open in your editor at the right line.',
      },
      {
        title: 'A closer look at changes',
        detail:
          'The changes panel has a file tree and its own search. It can leave out tests, and copies a file’s path in a click.',
      },
      {
        title: 'Start a project from anywhere',
        detail:
          'Add a project by cloning it from a link, or make a new empty one. If you’re new, mikage shows which agents it found and helps you add your first project.',
      },
      {
        title: 'Keep the list in order',
        detail:
          'Select several conversations to pin, snooze, archive or delete them together. Mark one unread, pick exactly when a snoozed one comes back, and move through the list from the keyboard.',
      },
      {
        title: 'More from the message box',
        detail:
          'Type /model to switch models and /fork to start a new conversation from the last reply. Messages waiting for a busy agent can be sent right away or put in another order.',
      },
      {
        title: 'Watch setup happen',
        detail:
          'A new conversation shows each step while its own copy of your project is prepared. Cancel it if it takes too long, and press Retry to set it up again.',
      },
      {
        title: 'Your tools for every agent',
        detail:
          'Add a tool server once in settings and every agent can use it.',
      },
      {
        title: 'Make it comfortable',
        detail:
          'Make the text larger or smaller with ⌘= and ⌘-. Choose how mikage tells you an agent needs you: a notification, a sound, both or neither.',
      },
      {
        title: 'Stay up to date',
        detail:
          'The new About page shows your version and checks once a day for a newer one, then tells you how to get it. On a Mac, Homebrew now installs the app itself instead of building it.',
      },
      {
        title: 'Links and videos',
        detail:
          'A mikage:// link opens a conversation, or a new one with a message ready to send. A video from your computer that an agent puts in a reply plays in the conversation.',
      },
      {
        title: 'Fewer snags',
        detail:
          'A link with a password in it is refused when you clone, so the password is never saved. Dialogs keep what you typed when something goes wrong, and a setup you cancelled no longer reads as a failure.',
      },
    ],
  },
  {
    version: '0.5.0',
    date: '2026-12-23',
    summary:
      'Make mikage look and work the way you like, and see more of what your agents are doing.',
    changes: [
      {
        title: 'Pick your look',
        detail:
          'Choose from six themes, one for light mode and one for dark. You can add your own too.',
      },
      {
        title: 'Ask on the side',
        detail:
          'Type /side or /btw with a question and a side chat opens next to the conversation. It knows what’s been said, and answers while the agent keeps working.',
      },
      {
        title: 'A suggested next message',
        detail:
          'When an agent finishes, the empty message box suggests what you might say next. Press Tab to use it, or turn suggestions off in settings.',
      },
      {
        title: 'Your own shortcuts',
        detail:
          'Change the shortcut for any command in settings. mikage tells you when one is already taken. Commands are in the menu bar now too.',
      },
      {
        title: 'Quote what was said',
        detail:
          'Select any text in a conversation and press Cite to quote it in your message.',
      },
      {
        title: 'From a reply to the terminal',
        detail:
          'A command in a reply has a Run in terminal button. Select what the terminal printed to add it to your message.',
      },
      {
        title: 'Know why an agent went quiet',
        detail:
          'The conversation now shows when an agent is making room in its memory, and when it’s waiting to retry after a failed request.',
      },
      {
        title: 'Start from the latest code',
        detail:
          'A new conversation’s copy of your project now starts from the newest code on your remote, so agents don’t work from an old version. You can turn this off in settings.',
      },
      {
        title: 'Branches you can read',
        detail:
          'A new conversation’s branch is named after what you asked, like mikage/fix-the-login-test, instead of a long code. Set the prefix in settings.',
      },
      {
        title: 'Pictures in replies',
        detail:
          'A picture from your computer that an agent puts in a reply now shows in the conversation. Click it to see it larger.',
      },
      {
        title: 'Find your place',
        detail:
          'The window’s title names the open project and conversation. A pencil in the list marks conversations with a message you haven’t sent.',
      },
      {
        title: 'Fewer snags',
        detail:
          'A conversation that was cut off while it was being set up now recovers the next time mikage starts. A number of days typed in settings now sticks, and opening a long message no longer makes the conversation jump.',
      },
    ],
  },
  {
    version: '0.4.0',
    date: '2026-12-22',
    summary:
      'More ways to steer your agents, and more they can do while you’re away.',
    changes: [
      {
        title: 'Carry on after a limit',
        detail:
          'When Claude Code or Codex reaches its usage limit, the conversation waits. Have it carry on by itself when the limit resets, or try again when you like.',
      },
      {
        title: 'Comment on the changes',
        detail:
          'Pick the lines you mean and say what you think. Your comments go to the agent with your next message, or on their own.',
      },
      {
        title: 'Find what was said',
        detail:
          'Search now looks inside messages and opens the conversation at the right spot. In a long one, marks along the left edge take you to each message you sent.',
      },
      {
        title: 'Paste almost anything',
        detail:
          'Paste a screenshot or copied files to attach them. Very long text becomes a file too, instead of filling the message box.',
      },
      {
        title: 'Work in your own folder',
        detail:
          'A new conversation can work directly in your project instead of its own copy. It asks before it commits to your main branch.',
      },
      {
        title: 'Fix a message before it’s read',
        detail:
          'Edit a message that’s still waiting in line, without losing its place. In an empty message box, the up arrow brings back ones you sent before.',
      },
      {
        title: 'Start over, same conversation',
        detail:
          'Type /clear and the agent no longer sees earlier messages, though you still can. For agents that report it, a ring by the message box shows how full their memory is.',
      },
      {
        title: 'Follow work in the background',
        detail:
          'When Claude Code or pi goes back to work by itself, you now see what it did. You can also see what Claude Code still has running, and stop it.',
      },
      {
        title: 'Be sure what you approve',
        detail:
          'What you allowed or declined now stays in the conversation. Enter can no longer approve a request hidden behind the changes, or the wrong one when another arrives in the inbox.',
      },
      {
        title: 'Agents stay in bounds',
        detail:
          'An agent with limited access can no longer delete your projects, or hand work to a conversation that’s allowed to do more.',
      },
      {
        title: 'Quiet conversations settle themselves',
        detail:
          'After 7 days without activity a conversation settles on its own, and its copy of your project is kept. Pin one to keep it in your list, or change this in settings.',
      },
      {
        title: 'Your Mac stays awake',
        detail:
          'Your Mac won’t fall asleep while agents work. Closing the lid still puts it to sleep, and you can turn this off in settings.',
      },
      {
        title: 'Fewer snags',
        detail:
          'A message that can’t be sent stays with you. Conversations get stuck less often after a restart, and mikage no longer removes a folder you opened as a project.',
      },
    ],
  },
  {
    version: '0.3.0',
    date: '2026-12-21',
    summary:
      'Keep an eye on usage, let mikage tidy up, and lose less along the way.',
    changes: [
      {
        title: 'See what you’ve used',
        detail:
          'Open Usage to see the cost and tokens your agents report, by day and by model, and how much of your limits is left.',
      },
      {
        title: 'Tidy up on its own',
        detail:
          'mikage can remove copies of your project you’re done with, like ones already merged. You choose the rules in settings, and it’s off until you do.',
      },
      {
        title: 'Changed your mind?',
        detail:
          'Un-settle a conversation to put it back in your list and carry on, without having to send a message.',
      },
      {
        title: 'Steer or wait your turn',
        detail:
          'Choose whether a message sent while an agent works steers it or waits in line. Messages that steer now show in the conversation right away.',
      },
      {
        title: 'Pictures you can see',
        detail:
          'Drop files straight onto the message box. Images show as previews, and a click in the conversation opens them full size.',
      },
      {
        title: 'Follow work that’s handed off',
        detail:
          'When one agent passes a job to another, see who has it, what they’re doing and how long it has taken.',
      },
      {
        title: 'Agents stay within bounds',
        detail:
          'An agent can no longer schedule work with more access than it has, or change the access new conversations start with.',
      },
      {
        title: 'Your work is safer',
        detail:
          'Settling a conversation stops its agent first, and keeps its copy of your project if it holds commits saved nowhere else.',
      },
      {
        title: 'Fewer stuck conversations',
        detail:
          'Stopping, steering and retrying are more dependable, and sending work to GitHub gives up after 10 minutes instead of hanging.',
      },
      {
        title: 'Windows that stay put',
        detail:
          'A click on an empty part of settings no longer closes it, and typing there no longer ends up in your message.',
      },
      {
        title: 'Every shortcut in one place',
        detail: 'Settings now has a page that lists the keyboard shortcuts.',
      },
    ],
  },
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
