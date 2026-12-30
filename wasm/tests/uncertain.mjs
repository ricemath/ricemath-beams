import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load} from '../js/beams.js';
const beams = await load(readFileSync(process.argv[2]));
let count = 0;
for (const line of readFileSync('tests/data/uncertain_reference.tsv', 'utf8').split('\n')) {
  if (!line || line.startsWith('#')) continue;
  const [name, vs, us, corr, gs, sigma] = line.split('\t');
  if (corr !== 'none') continue;
  const values = vs.split(',').map(Number), deviations = us.split(',').map(Number);
  const inputs = values.map((value, k) => ({value, stdDev: deviations[k]}));
  let result, plain;
  if (name.startsWith('influence_')) {
    const method = name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
    result = beams.f64[method](...inputs);
    plain = beams.f64[method](...values);
  } else {
    const [kind, method, output] = name.split(':');
    const n = kind.endsWith('point') ? 3 : 2;
    const field = output.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
    const measured = beams.f64[method](kind, inputs.slice(0, n), ...inputs.slice(n));
    const numeric = beams.f64[method](kind, values.slice(0, n), ...values.slice(n));
    if (method === 'extremes') {
      const group = output.startsWith('moment') ? 'moment' : 'deflection';
      const item = output.endsWith('_x') ? 'x' : 'value';
      result = measured[group][item]; plain = numeric[group][item];
    } else { result = measured[field]; plain = numeric[field]; }
  }
  assert.equal(result.value, plain);
  const expected = gs.split(',').map(Number);
  result.gradient.forEach((v, k) => assert.ok(Math.abs(v - expected[k]) <= 1e-9 * Math.abs(expected[k]) + (name.startsWith("influence_") ? 1e-45 : 64 * Number.EPSILON * Math.max(...expected.map(Math.abs)))));
  assert.ok(Math.abs(result.stdDev - Number(sigma)) <= 1e-9 * Number(sigma));
  count++;
}
assert.ok(count >= 30);
for (const api of [beams.f64, beams.f32]) {
  assert.equal(api.influenceReactionA(4, {value: 2, stdDev: 0}).stdDev, 0);
  { const mixed = api.influenceReactionA(4, {value: 2, stdDev: 0.01}); const both = api.influenceReactionA({value: 4, stdDev: 0}, {value: 2, stdDev: 0.01}); assert.ok(mixed.gradient[0] !== 0 && Math.abs(mixed.gradient[0] - both.gradient[0]) <= 1e-12); }
  for (const stdDev of [-1, Infinity, NaN]) assert.throws(() => api.influenceReactionA(4, {value: 2, stdDev}), /std_dev/);
  class Uncertain { constructor() { this.value = 2; this.stdDev = 0.1; } }
  assert.throws(() => api.influenceReactionA(4, new Uncertain()), /correlation/);
  assert.throws(() => api.influenceReactionA(-1, {value: 2, stdDev: 0.01}), /span/);
  assert.throws(() => api.at('simple_uniform', [4, {value: 3, stdDev: 0.01}], 2, -1, 3), /e/);
  const warnings = [], previous = console.warn;
  console.warn = (s) => warnings.push(s);
  try {
    const result = api.influenceReactionA(4, {value: 0.1, stdDev: 0.1});
    assert.ok(result.warnings.some(s => s.includes('load_x')));
    assert.ok(warnings.length);
    const corner = api.influenceMoment(4, 2, {value: 2, stdDev: 0.01});
    assert.ok(corner.warnings.some(s => s.includes('load_x - section')));
    assert.throws(() => api.influenceShear(4, 2, {value: 2, stdDev: 0.01}), /jump/);
    const response = api.at('simple_point', [4, {value: 2, stdDev: 0.01}, 3], 2, 21, 3);
    assert.equal(response.shear, null);
    assert.match(response.unavailable.shear, /jump/);
    assert.equal(response.moment.value, api.at('simple_point', [4, 2, 3], 2, 21, 3).moment);
  } finally { console.warn = previous; }
}
console.log(`uncertainty: ${count} independent reference rows, both precisions, errors and seams passed`);
