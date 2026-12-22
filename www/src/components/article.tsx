import { useEffect } from 'react';

import type { Docs, Page } from '../lib/docs';
import { mark, useRead } from '../lib/read';
import { useRider } from '../lib/rider';
import { url } from '../lib/route';
import { Ghost } from './ghost';
import { Prose } from './prose';

function Outline({ docs, page }: { docs: Docs; page: Page }) {
  const read = useRead();
  const { rider, track } = useRider(docs.pages.indexOf(page));

  return (
    <nav
      aria-label='Documentation'
      className='sticky top-24 hidden self-start md:block'
    >
      <div ref={track} className='relative space-y-7'>
        <div ref={rider} aria-hidden='true' className='hopper [--ghost:30px]'>
          <div>
            <Ghost size='100%' follow />
          </div>
        </div>
        {docs.sections.map((section) => (
          <div key={section.name}>
            <h2 className='text-ink-3 mb-2 pl-11 text-[13px]'>
              {section.name}
            </h2>
            <ul>
              {section.pages.map(({ slug, title }) => (
                <li key={slug}>
                  <a
                    href={url(slug)}
                    aria-current={slug === page.slug ? 'page' : undefined}
                    className='text-ink-2 hover:text-ink aria-[current]:text-ink flex min-h-9 items-center text-[14px] transition-colors'
                  >
                    <span className='flex w-[30px] shrink-0 justify-center'>
                      <span
                        data-dot
                        data-eaten={read.has(slug) ? '' : undefined}
                        className='dot dot-small'
                      />
                    </span>
                    <span className='pl-3.5'>{title}</span>
                  </a>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
    </nav>
  );
}

export function Article({ docs, page }: { docs: Docs; page: Page }) {
  const next = docs.pages[docs.pages.indexOf(page) + 1];

  useEffect(() => mark(page.slug), [page]);

  return (
    <div className='mx-auto grid max-w-[1120px] grid-cols-[minmax(0,1fr)] gap-x-16 px-5 pt-6 pb-24 sm:px-6 md:grid-cols-[230px_minmax(0,640px)] md:pt-[72px] md:pb-32 lg:gap-x-24'>
      <Outline docs={docs} page={page} />
      <main>
        <a
          href={url('')}
          className='text-ink-2 hover:text-ink mb-4 inline-flex min-h-11 items-center text-[14px] transition-colors md:hidden'
        >
          ← All documentation
        </a>
        <Prose key={page.slug} page={page} />
        <a
          href={url(next?.slug ?? '')}
          className='group mt-20 flex items-center justify-between gap-6'
        >
          <span>
            <span className='text-ink-3 block text-[14px]'>
              {next ? 'Next' : 'That’s the last one'}
            </span>
            <span className='mt-1.5 block text-[24px] leading-[1.2] font-[540] tracking-[-0.035em] md:text-[30px]'>
              {next?.title ?? 'Back to the start'}
            </span>
          </span>
          <span className='bg-cheek size-4 shrink-0 rounded-full transition-transform duration-300 group-hover:scale-150' />
        </a>
      </main>
    </div>
  );
}
