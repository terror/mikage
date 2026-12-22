import { useSyncExternalStore } from 'react';

const KEY = 'mikage-docs-read';

const load = (): ReadonlySet<string> => {
  try {
    return new Set(JSON.parse(localStorage.getItem(KEY) ?? '[]'));
  } catch {
    return new Set();
  }
};

const listeners = new Set<() => void>();

let read = load();

const subscribe = (change: () => void) => {
  listeners.add(change);
  return () => listeners.delete(change);
};

export const useRead = () => useSyncExternalStore(subscribe, () => read);

export function mark(slug: string) {
  if (read.has(slug)) return;

  read = new Set([...read, slug]);

  listeners.forEach((change) => change());

  try {
    localStorage.setItem(KEY, JSON.stringify([...read]));
  } catch {
    return;
  }
}
