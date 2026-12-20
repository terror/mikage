import { useState } from 'react';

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
    'Is the demo the real app?',
    'Yes. The same Rust app, compiled to WebAssembly and drawn by Rune into a canvas. Only the agents are scripted.',
  ],
  [
    'Is it ready?',
    'It is early and moving fast. It is built in the open, and every flow it guarantees is listed with the test that covers it.',
  ],
];

export function Faq() {
  const [open, setOpen] = useState(0);

  return (
    <section className='mx-auto max-w-[1120px] px-5 pt-20 sm:px-6 sm:pt-32'>
      <div className='border-line overflow-hidden rounded-[14px] border'>
        <div className='border-line flex justify-between border-b px-4 py-3 sm:px-5 sm:py-3.5'>
          <Label>Questions</Label>
          <Label>{String(QUESTIONS.length).padStart(2, '0')}</Label>
        </div>
        {QUESTIONS.map(([question, answer], index) => (
          <div key={question} className='border-line border-b last:border-b-0'>
            <button
              type='button'
              aria-expanded={open === index}
              onClick={() => setOpen(open === index ? -1 : index)}
              className='hover:bg-panel flex w-full items-center justify-between gap-4 px-4 py-4 text-left font-mono text-[14px] transition-colors sm:px-5 sm:py-[18px] sm:text-[15px]'
            >
              <span>{question}</span>
              <span className='text-ink-3 text-[18px]'>
                {open === index ? '−' : '+'}
              </span>
            </button>
            {open === index && (
              <p className='text-ink-2 rise max-w-[720px] px-4 pb-5 text-[14px] leading-[1.65] sm:px-5 sm:text-[15px]'>
                {answer}
              </p>
            )}
          </div>
        ))}
      </div>
    </section>
  );
}
