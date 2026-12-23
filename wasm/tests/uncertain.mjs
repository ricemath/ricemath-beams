import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load} from '../js/beams.js';
const beams = await load(readFileSync(process.argv[2]));
let count = 0;
for (const line of readFileSync('tests/data/uncertain_reference.tsv', 'utf8').split('\n')) {
  if (!line || line.startsWith('#')) continue;
  const [name, vs, us, corr, gs, sigma] = line.split('\t');
  if (corr !== 'none' || !name.startsWith('influence_')) continue;
  const values = vs.split(',').map(Number), deviations = us.split(',').map(Number);
  const method = name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
  const result = beams.f64[method](...values.map((value, k) => ({value, stdDev: deviations[k]})));
  assert.equal(result.value, beams.f64[method](...values));
  const expected = gs.split(',').map(Number);
  result.gradient.forEach((v, k) => assert.ok(Math.abs(v - expected[k]) <= 1e-9 * Math.abs(expected[k]) + 1e-45));
  assert.ok(Math.abs(result.stdDev - Number(sigma)) <= 1e-9 * Number(sigma));
  count++;
}
assert.ok(count >= 30);
for (const api of [beams.f64, beams.f32]) {
  assert.equal(api.influenceReactionA(4, {value: 2, stdDev: 0}).stdDev, 0);
  for (const stdDev of [-1, Infinity, NaN]) assert.throws(() => api.influenceReactionA(4, {value: 2, stdDev}), /std_dev/);
  class Uncertain { constructor() { this.value = 2; this.stdDev = 0.1; } }
  assert.throws(() => api.influenceReactionA(4, new Uncertain()), /correlation/);
  const warnings = [], previous = console.warn;
  console.warn = (s) => warnings.push(s);
  try {
    const result = api.influenceReactionA(4, {value: 0.1, stdDev: 0.1});
    assert.ok(result.warnings.some(s => s.includes('load_x')));
    assert.ok(warnings.length);
    const corner = api.influenceMoment(4, 2, {value: 2, stdDev: 0.01});
    assert.ok(corner.warnings.length);
    assert.throws(() => api.influenceShear(4, 2, {value: 2, stdDev: 0.01}), /jump/);
    const response = api.at('simple_point', [4, {value: 2, stdDev: 0.01}, 3], 2, 21, 3);
    assert.equal(response.shear, null);
    assert.match(response.unavailable.shear, /jump/);
    assert.equal(response.moment.value, api.at('simple_point', [4, 2, 3], 2, 21, 3).moment);
  } finally { console.warn = previous; }
}
console.log(`uncertainty: ${count} independent influence reference rows, both precisions, errors and seams passed`);
