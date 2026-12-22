import { useEffect, useRef, useState } from 'react';

const BODY =
  'M2 18V11a5.25 5.25 0 0 1 10-1.4a5.25 5.25 0 0 1 10 1.4v7a2 2 0 0 1-4 0v-2a2 2 0 0 0-4 0v2a2 2 0 0 1-4 0v-2a2 2 0 0 0-4 0v2a2 2 0 0 1-4 0Z';

export function Ghost({
  awake = true,
  float = false,
  follow = false,
  size = 24,
}: {
  awake?: boolean;
  float?: boolean;
  follow?: boolean;
  size?: number | string;
}) {
  const ref = useRef<SVGSVGElement>(null);
  const [look, setLook] = useState({ x: 0, y: 0 });

  useEffect(() => {
    if (!follow) return;

    const move = (event: PointerEvent) => {
      const rect = ref.current?.getBoundingClientRect();
      if (!rect) return;
      const dx = event.clientX - (rect.left + rect.width / 2);
      const dy = event.clientY - (rect.top + rect.height / 2);
      const distance = Math.hypot(dx, dy) || 1;
      const reach = Math.min(1, distance / 400) * 0.7;
      setLook({ x: (dx / distance) * reach, y: (dy / distance) * reach });
    };

    window.addEventListener('pointermove', move);
    return () => window.removeEventListener('pointermove', move);
  }, [follow]);

  return (
    <div
      className={float ? 'animate-bob' : undefined}
      style={{ width: size, height: size }}
    >
      <svg
        ref={ref}
        viewBox='0 0 24 24'
        width={size}
        height={size}
        aria-hidden='true'
      >
        <ellipse
          cx='12'
          cy='22.25'
          rx='8'
          ry='1'
          fill='#fafafa'
          opacity='0.2'
        />
        <path d={BODY} fill='#fafafa' />
        {awake ? (
          <g
            style={{
              transform: `translate(${look.x}px, ${look.y}px)`,
              transition: 'transform 120ms ease-out',
            }}
          >
            <g className='blink'>
              <circle cx='8' cy='10.25' r='1.5' fill='#000' />
              <circle cx='16' cy='10.25' r='1.5' fill='#000' />
            </g>
          </g>
        ) : (
          <g fill='none' stroke='#000' strokeWidth='1' strokeLinecap='round'>
            <path d='M6.5 10.25q1.5 1.25 3 0' />
            <path d='M14.5 10.25q1.5 1.25 3 0' />
          </g>
        )}
        <ellipse cx='5' cy='12.5' rx='1.1' ry='0.65' fill='#ff8fa3' />
        <ellipse cx='19' cy='12.5' rx='1.1' ry='0.65' fill='#ff8fa3' />
      </svg>
    </div>
  );
}
