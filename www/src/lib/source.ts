import { useEffect, useState } from 'react';

export type Source = 'app' | 'video' | 'none';

export const BASE = import.meta.env.BASE_URL;

const probe = async (path: string, type: string) => {
  const response = await fetch(BASE + path, { method: 'HEAD' }).catch(
    () => null
  );

  return (
    response?.ok === true &&
    (response.headers.get('content-type') ?? '').includes(type)
  );
};

export function useSource() {
  const [source, setSource] = useState<Source>('none');

  useEffect(() => {
    (async () => {
      if (await probe('demo/app.js', 'javascript')) return setSource('app');
      if (await probe('media/demo.mp4', 'video/')) setSource('video');
    })();
  }, []);

  return source;
}
