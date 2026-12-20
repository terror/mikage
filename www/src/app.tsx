import { useCallback, useRef, useState } from 'react';

import { Demo } from './components/demo';
import { Faq } from './components/faq';
import { Features } from './components/features';
import { Footer } from './components/footer';
import { Hero } from './components/hero';
import { How } from './components/how';
import { Install } from './components/install';
import { Nav } from './components/nav';
import { Ticker } from './components/ticker';

export function App() {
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
      <Ticker />
      <main>
        <Hero onWake={wake} />
        <Demo ref={frame} started={started} onStart={wake} />
        <How />
        <Features />
        <Install />
        <Faq />
      </main>
      <Footer />
    </>
  );
}
