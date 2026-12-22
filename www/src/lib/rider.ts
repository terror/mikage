import { useLayoutEffect, useRef } from 'react';

export function useRider(index: number) {
  const track = useRef<HTMLDivElement>(null);
  const rider = useRef<HTMLDivElement>(null);
  const last = useRef(index);

  useLayoutEffect(() => {
    const container = track.current;
    const ghost = rider.current;

    if (!container || !ghost) return;

    const move = () => {
      const dot = container.querySelectorAll('[data-dot]')[index];

      if (!dot) return;

      const from = container.getBoundingClientRect();
      const to = dot.getBoundingClientRect();
      const x = to.left + to.width / 2 - from.left;
      const y = to.top + to.height / 2 - from.top;

      ghost.style.translate = `${x}px ${y}px`;
    };

    move();

    const frame = requestAnimationFrame(() => {
      ghost.dataset.ready = '';
    });

    const still = window.matchMedia('(prefers-reduced-motion: reduce)');

    if (last.current !== index && !still.matches) {
      ghost.firstElementChild?.animate(
        [{ scale: '1' }, { scale: '1.16 0.88' }, { scale: '1' }],
        { delay: 220, duration: 220, easing: 'ease-out' }
      );
    }

    last.current = index;

    const observer = new ResizeObserver(move);
    observer.observe(container);

    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
    };
  }, [index]);

  return { rider, track };
}
