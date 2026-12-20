import { useCallback, useRef, useState } from 'react';

import { Demo } from './components/demo';
import { Hero } from './components/hero';
import { Nav } from './components/nav';
import { useSource } from './lib/source';

export function App() {
  const source = useSource();
  const [started, setStarted] = useState(false);
  const frame = useRef<HTMLIFrameElement>(null);

  const wake = useCallback(() => {
    setStarted(true);
    document.getElementById('demo')?.scrollIntoView({ behavior: 'smooth' });
    window.setTimeout(() => frame.current?.focus(), 600);
  }, []);

  return (
    <>
      <Nav />
      <main>
        <Hero live={source === 'app'} onWake={wake} />
        <Demo ref={frame} source={source} started={started} onStart={wake} />
      </main>
    </>
  );
}
