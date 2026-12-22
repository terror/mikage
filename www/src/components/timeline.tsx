import { useEffect, useRef } from 'react';

import { RELEASES, type Release } from '../lib/releases';
import { useTrail } from '../lib/trail';
import { Ghost } from './ghost';

const DOWNLOADS = 'https://github.com/terror/mikage/releases/tag/';

const DATE = new Intl.DateTimeFormat('en-US', {
  dateStyle: 'long',
  timeZone: 'UTC',
});

function Version({ release }: { release: Release }) {
  return (
    <header className='mb-6 md:sticky md:top-24 md:-mt-2.5 md:mb-0 md:self-start'>
      <h2 className='text-[44px] leading-none font-[540] tracking-[-0.05em] tabular-nums md:text-[52px]'>
        <a
          href={`#${release.version}`}
          className='hover:text-cheek transition-colors'
        >
          {release.version}
        </a>
      </h2>
      <p className='text-ink-3 mt-3 text-[14px]'>
        <time dateTime={release.date}>
          {DATE.format(new Date(release.date))}
        </time>
      </p>
      <a
        href={DOWNLOADS + release.version}
        className='text-ink-2 hover:text-ink mt-1 inline-block text-[14px] underline-offset-4 transition-colors hover:underline'
      >
        Download
      </a>
    </header>
  );
}

function Changes({ release }: { release: Release }) {
  return (
    <div className='max-w-[600px]'>
      <p className='text-ink-2 text-[18px] leading-[1.6] text-pretty'>
        {release.summary}
      </p>
      <ul className='mt-10 space-y-9'>
        {release.changes.map((change) => (
          <li key={change.title} className='relative'>
            <span data-stop='change' className='pellet' />
            <h3 className='text-[20px] leading-[1.4] font-[560] tracking-[-0.015em]'>
              {change.title}
            </h3>
            <p className='text-ink-2 mt-1.5 text-[16px] leading-[1.6] text-pretty'>
              {change.detail}
            </p>
          </li>
        ))}
      </ul>
    </div>
  );
}

export function Timeline() {
  const trail = useRef<HTMLDivElement>(null);
  const ghost = useRef<HTMLDivElement>(null);
  const finished = useTrail(trail, ghost);

  useEffect(() => {
    const id = decodeURIComponent(window.location.hash.slice(1));
    document.getElementById(id)?.scrollIntoView();
  }, []);

  return (
    <div
      ref={trail}
      id='top'
      className='trail relative mx-auto max-w-[1120px] px-6 pt-14 pb-24 md:pt-[88px] md:pb-32'
    >
      <div ref={ghost} aria-hidden='true' className='rider'>
        <div>
          <Ghost awake={!finished} float follow={!finished} size='100%' />
        </div>
      </div>

      <header className='trail-body relative'>
        <span
          data-stop='start'
          className='absolute top-[0.5em] text-[46px] sm:text-[76px]'
        />
        <h1 className='text-[46px] leading-none font-[540] tracking-[-0.055em] sm:text-[76px]'>
          Changelog
        </h1>
        <p className='text-ink-2 mt-4 text-[16px] sm:text-[18px]'>
          What’s new in mikage.
        </p>
      </header>

      {RELEASES.map((release) => (
        <section
          key={release.version}
          id={release.version}
          className='trail-release relative pt-20 md:pt-28'
        >
          <span data-stop='release' className='pellet pellet-release' />
          <Version release={release} />
          <Changes release={release} />
        </section>
      ))}

      <p className='trail-body text-ink-2 relative pt-20 text-[16px] leading-[1.6] md:pt-28 md:text-[18px]'>
        <span data-stop='end' className='absolute bottom-[0.8em]' />
        All caught up.
      </p>
    </div>
  );
}
