import { expect, test } from 'bun:test';

import { STEPS, step } from './steps';

test('step clamps to the first and last step', () => {
  expect(step(0, -1)).toBe(0);
  expect(step(0, 1)).toBe(1);
  expect(step(STEPS.length - 1, 1)).toBe(STEPS.length - 1);
});
