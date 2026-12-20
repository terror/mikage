import { Label } from './label';

const QUESTIONS = [
  [
    'Is it free?',
    'Yes. mikage is open source and dedicated to the public domain under CC0.',
  ],
  [
    'Does my code leave my machine?',
    'Only through the agents you run. The mikage server listens on localhost and keeps its log on your disk.',
  ],
  [
    'Which agents does it support?',
    'Claude Code, Codex and pi out of the box, and any agent that speaks the Agent Client Protocol.',
  ],
  [
    'What happens when I close the window?',
    'Nothing. The server keeps your agents running, and the app catches up from the log when you come back.',
  ],
  [
    'Is it ready?',
    'It is early and moving fast. It is built in the open, and every flow it guarantees is listed with the test that covers it.',
  ],
];

export function Faq() {
  return (
    <section className='mx-auto max-w-3xl px-6 pt-28'>
      <Label>Questions</Label>
      <dl className='border-line mt-5 divide-y divide-[var(--color-line)] border-y'>
        {QUESTIONS.map(([question, answer]) => (
          <div
            key={question}
            className='grid gap-2 py-5 sm:grid-cols-[1fr_1.4fr]'
          >
            <dt className='font-mono text-[14px]'>{question}</dt>
            <dd className='text-ink-2 text-[15px] leading-[1.6]'>{answer}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
