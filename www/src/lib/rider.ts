import { useLayoutEffect, useRef } from 'react';

type Motion = { speedX: number; speedY: number; x: number; y: number };

const PULL = 10;

const spring = (offset: number, speed: number, seconds: number) => {
  const push = speed + PULL * offset;
  const fade = Math.exp(-PULL * seconds);

  return {
    offset: (offset + push * seconds) * fade,
    speed: (speed - PULL * push * seconds) * fade,
  };
};

export function useRider(index: number) {
  const track = useRef<HTMLDivElement>(null);
  const rider = useRef<HTMLDivElement>(null);
  const motion = useRef<Motion | null>(null);

  useLayoutEffect(() => {
    const container = track.current;
    const ghost = rider.current;

    if (!container || !ghost) return;

    let frame = 0;

    const place = (next: Motion) => {
      motion.current = next;
      ghost.style.translate = `${next.x}px ${next.y}px`;
    };

    const target = () => {
      const dot = container.querySelectorAll('[data-dot]')[index];

      if (!dot) return null;

      const from = container.getBoundingClientRect();
      const to = dot.getBoundingClientRect();

      return {
        x: to.left + to.width / 2 - from.left,
        y: to.top + to.height / 2 - from.top,
      };
    };

    const jump = () => {
      const to = target();

      if (to) place({ ...to, speedX: 0, speedY: 0 });
    };

    const glide = (before: number) => (now: number) => {
      const to = target();
      const from = motion.current;

      frame = 0;

      if (!to || !from) return;

      const seconds = Math.max(0, now - before) / 1000;
      const x = spring(from.x - to.x, from.speedX, seconds);
      const y = spring(from.y - to.y, from.speedY, seconds);
      const distance = Math.hypot(x.offset, y.offset);

      if (distance < 0.3 && Math.hypot(x.speed, y.speed) < 5) return jump();

      place({
        speedX: x.speed,
        speedY: y.speed,
        x: to.x + x.offset,
        y: to.y + y.offset,
      });

      frame = requestAnimationFrame(glide(now));
    };

    const still = window.matchMedia('(prefers-reduced-motion: reduce)');

    if (motion.current && !still.matches) {
      frame = requestAnimationFrame(glide(performance.now()));
    } else {
      jump();
    }

    const observer = new ResizeObserver(() => {
      if (frame === 0) jump();
    });

    observer.observe(container);

    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
    };
  }, [index]);

  return { rider, track };
}
