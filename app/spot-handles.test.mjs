import test from 'node:test';
import assert from 'node:assert/strict';
import { ringRadius, resized, placeOf } from './spot-handles.js';

test('a ring stays large enough for a finger and grows with its patch', () => {
  assert.equal(ringRadius(0.001, 270), 20);
  assert(ringRadius(0.1, 500) > ringRadius(0.05, 500));
});
test('the knob scales a patch, keeps its colour and stays in the stored range', () => {
  assert.equal(resized(-20, 25, 28), -40);
  assert.equal(resized(20, 25, -14), 10);
  assert.equal(resized(-20, 25, 900), -100);
  assert.equal(resized(20, 25, -900), 4);
  assert.equal(resized(20, 25, 0), 20);
  // The ring's edge follows the finger.
  assert(Math.abs(ringRadius(0.1 * resized(20, 40, 10) / 20, 400) - ringRadius(0.1, 400) - 10) < 1.5);
});
test('only a touch on the coat has a place', () => {
  assert.deepEqual(placeOf(Float32Array.of(-0.254, 1)), [-25, 100]);
  assert.equal(placeOf([]), null);
  assert.equal(placeOf([0]), null);
  assert.equal(placeOf(undefined), null);
});
