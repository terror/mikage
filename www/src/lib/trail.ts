import { type RefObject, useEffect, useState } from 'react';

const EASE_MS = 90;
const MAX_TILT = 16;

const clamp = (value: number, low: number, high: number) =>
  Math.min(high, Math.max(low, value));

export function useTrail(
  trail: RefObject<HTMLElement | null>,
  ghost: RefObject<HTMLElement | null>
) {
  const [finished, setFinished] = useState(false);

  useEffect(() => {
    const container = trail.current;
    const rider = ghost.current;

    if (!container || !rider) return;

    const still = window.matchMedia('(prefers-reduced-motion: reduce)');
    const elements = [
      ...container.querySelectorAll<HTMLElement>('[data-stop]'),
    ];

    let stops: number[] = [];
    let position: number | null = null;
    let eaten = 0;
    let frame = 0;
    let last = 0;

    const measure = () => {
      const top = container.getBoundingClientRect().top;

      stops = elements.map((element) => {
        const rect = element.getBoundingClientRect();
        return rect.top + rect.height / 2 - top;
      });
    };

    const target = () => {
      const room = document.documentElement.scrollHeight - window.innerHeight;
      const progress = room > 0 ? clamp(window.scrollY / room, 0, 1) : 0;
      return stops[0] + (stops[stops.length - 1] - stops[0]) * progress;
    };

    const gulp = (stop: HTMLElement) => {
      if (still.matches) return;

      const [wide, flat, duration] =
        stop.dataset.stop === 'release' ? [1.35, 1.35, 420] : [1.12, 0.9, 160];

      rider.firstElementChild?.animate(
        [{ scale: '1' }, { scale: `${wide} ${flat}` }, { scale: '1' }],
        { duration, easing: 'ease-out' }
      );
    };

    const eat = (y: number) => {
      const count = stops.filter((stop) => stop <= y + 1).length;

      if (count === eaten) return;

      elements.forEach((element, index) =>
        element.toggleAttribute('data-eaten', index < count)
      );

      if (count > eaten) gulp(elements[count - 1]);

      eaten = count;
      setFinished(count === stops.length);
    };

    const step = (now: number) => {
      const goal = target();
      const from = position ?? stops[0];
      const distance = goal - from;
      const settled = still.matches || Math.abs(distance) < 0.5;
      const elapsed = Math.min(now - last, 32);

      position = settled
        ? goal
        : from + distance * (1 - Math.exp(-elapsed / EASE_MS));

      const tilt = settled ? 0 : clamp(distance / 12, -MAX_TILT, MAX_TILT);

      rider.style.transform = `translateY(${position}px) rotate(${tilt}deg)`;
      last = now;
      eat(position);
      frame = settled ? 0 : requestAnimationFrame(step);
    };

    const wake = () => {
      if (frame !== 0) return;
      last = performance.now();
      frame = requestAnimationFrame(step);
    };

    const observer = new ResizeObserver(() => {
      measure();
      wake();
    });

    observer.observe(container);
    window.addEventListener('resize', wake);
    window.addEventListener('scroll', wake, { passive: true });

    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
      window.removeEventListener('resize', wake);
      window.removeEventListener('scroll', wake);
    };
  }, [ghost, trail]);

  return finished;
}
