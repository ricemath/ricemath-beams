import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';

const read = (path) => readFileSync(path, 'utf8');
const guide = 'docs/guide/numbers-with-an-uncertainty.md';

test('plain examples precede uncertainty and explain unchanged calls', () => {
  const page = read(guide);
  assert.equal([...page.matchAll(/^## (.+)$/gm)][1][1], 'Without uncertainty nothing changes');
  for (const path of [guide, 'README.md']) {
    const text = read(path);
    assert.ok(text.indexOf('```rust') < text.indexOf('SimplePoint::new_u'));
    assert.match(text, /same.*(?:type|signature)/i);
  }
  assert.ok(read('docs/guide/index.md').includes('numbers-with-an-uncertainty.md'));
});

test('function reference states measured forms, warnings and unavailable outputs', () => {
  const page = read('docs/pages/functions.md');
  const names = ['SimplePoint', 'SimpleUniform', 'SimplePartialUniform', 'SimpleTriangular',
    'SimpleCouple', 'SimpleEndMoments', 'CantileverPoint', 'CantileverUniform',
    'CantileverEndCouple', 'CantileverPartialUniform', 'CantileverTriangular',
    'FixedPoint', 'FixedUniform', 'ProppedPoint', 'ProppedUniform', 'OverhangPoint',
    'OverhangUniform', ...['reaction_a', 'reaction_b', 'shear', 'moment', 'deflection', 'slope'].map(n => 'influence_' + n)];
  for (const name of names) {
    assert.equal(page.split('### ' + name + '\n').length - 1, 1, name + ': one reference section');
    const section = page.split('### ' + name + '\n')[1]?.split('\n##')[0];
    assert.ok(section, name);
    assert.match(section, /\*\*Uncertainty:\*\*/);
    assert.match(section, /(?:near_limit|plain numbers only)/);
    assert.match(section, /(?:unavailable|plain numbers only)/);
  }
  for (const name of ['LoadedBeam', 'continuous_at', 'moving_max_moment', 'search_extremes',
    'influence_reaction_a_batch', 'influence_reaction_b_batch',
    'influence_shear_batch', 'influence_moment_batch']) {
    const section = page.split('### ' + name + '\n')[1]?.split('\n##')[0];
    assert.match(section, /plain numbers only/);
  }
});

test('every guide program has an output checked by the gate', () => {
  const page = read(guide);
  const programs = [...page.matchAll(/<!-- run: ([\w-]+) -->\n```(\w+)\n([\s\S]*?)\n```\n\n```text\n([\s\S]*?)\n```/g)];
  assert.ok(programs.length >= 10);
  assert.equal([...page.matchAll(/^```(?!text)[\w]+/gm)].length, programs.length);
  for (const language of ['rust', 'c', 'go', 'javascript', 'python', 'r', 'perl', 'matlab', 'java', 'csharp', 'ada', 'fortran', 'cobol']) {
    assert.ok(programs.some(p => p[1] === language), language);
  }
  assert.ok(read('tools/gate.sh').includes('tools/run_uncertainty_docs.mjs'));
});
