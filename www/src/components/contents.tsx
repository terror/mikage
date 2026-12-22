import { useEffect, useRef, useState } from 'react';

import type { Docs } from '../lib/docs';
import { useRead } from '../lib/read';
import { useRider } from '../lib/rider';
import { url } from '../lib/route';
import { Ghost } from './ghost';

const LINGER = 600;
const SETTLE = 90;

export function Contents({ docs }: { docs: Docs }) {
  const read = useRead();
  const [pointed, setPointed] = useState<number | null>(null);
  const timer = useRef(0);

  const point = (index: number | null, delay: number) => {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setPointed(index), delay);
  };

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const { pages, sections } = docs;
  const unread = pages.findIndex(({ slug }) => !read.has(slug));
  const finished = unread === -1;
  const rest = finished ? pages.length : unread;
  const { rider, track } = useRider(pointed ?? rest);

  return (
    <main className='contents-page mx-auto max-w-[1120px] px-5 pt-14 pb-24 sm:px-6 md:pt-[88px] md:pb-32'>
      <header className='contents-body'>
        <h1 className='text-[clamp(38px,11.5vw,46px)] leading-none font-[540] tracking-[-0.055em] sm:text-[76px]'>
          {docs.title}
        </h1>
        <p className='text-ink-2 mt-4 text-[16px] sm:text-[18px]'>
          {docs.detail}
        </p>
      </header>

      <div
        ref={track}
        onPointerLeave={() => point(null, LINGER)}
        className='relative'
      >
        <div ref={rider} aria-hidden='true' className='hopper'>
          <div>
            <Ghost
              awake={!finished || pointed !== null}
              float
              follow
              size='100%'
            />
          </div>
        </div>

        {sections.map((section) => (
          <section key={section.name} className='contents-section'>
            <h2 className='text-ink-3 text-[15px] md:text-[20px] md:leading-9 md:font-[560] md:tracking-[-0.015em]'>
              {section.name}
            </h2>
            <ul className='space-y-6 md:space-y-9'>
              {section.pages.map((page) => {
                const index = pages.indexOf(page);

                return (
                  <li key={page.slug}>
                    <a
                      href={url(page.slug)}
                      onBlur={() => point(null, LINGER)}
                      onFocus={() => point(index, 0)}
                      onPointerEnter={() => point(index, SETTLE)}
                      className='contents-row'
                    >
                      <span className='contents-dot'>
                        <span
                          data-dot
                          data-eaten={read.has(page.slug) ? '' : undefined}
                          className='dot'
                        />
                      </span>
                      <span>
                        <span className='block text-[22px] leading-7 font-[540] tracking-[-0.035em] md:text-[30px] md:leading-9'>
                          {page.title}
                        </span>
                        <span className='text-ink-2 mt-1.5 block text-[15px] leading-[1.6] text-pretty md:text-[16px]'>
                          {page.detail}
                          {page.lesson && (
                            <span className='text-cheek'> Hands-on.</span>
                          )}
                        </span>
                      </span>
                    </a>
                  </li>
                );
              })}
            </ul>
          </section>
        ))}

        {finished && (
          <p className='contents-section contents-end text-ink-2 text-[16px] md:text-[18px]'>
            <span className='contents-dot'>
              <span data-dot className='dot opacity-0' />
            </span>
            That’s all of it. Go make something.
          </p>
        )}
      </div>
    </main>
  );
}
