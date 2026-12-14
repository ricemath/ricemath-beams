import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const read = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const machines = ['ubuntu-24.04-arm', 'macos-15', 'macos-15-intel', 'windows-2025', 'windows-11-arm'];
const processors = ['i686', 'armv7', 's390x', 'riscv64gc', 'powerpc64le'];

function check(text) {
  assert.match(text, /^on:\n  workflow_call:\n/m);
  assert.match(text, /^permissions:\n  contents: read\n/m);
  assert.doesNotMatch(text, /secrets|contents: write|id-token:|ricemath|beams/i);
  for (const input of ['crate-name', 'c-library-package', 'wasm-package', 'extra-args']) {
    assert.match(text, new RegExp(`^      ${input}:$`, 'm'));
  }
  const blocks = text.split(/^  (?:native|musl|emulated):$/m).slice(1);
  assert.equal(blocks.length, 3);
  for (const block of blocks) assert.match(block, /fail-fast: false/);
  const matrix = (block, key) => block.match(new RegExp(`${key}: \\[([^\\]]+)\\]`))?.[1].split(', ');
  assert.deepEqual(matrix(blocks[0], 'os'), machines);
  assert.deepEqual(matrix(blocks[1], 'os'), ['ubuntu-24.04', 'ubuntu-24.04-arm']);
  assert.match(blocks[1], /rust:1\.100\.1-alpine/);
  assert.match(blocks[1], /apk add --no-cache build-base/);
  for (const processor of processors) assert.ok(blocks[2].includes(`${processor}-unknown-linux-`));
  assert.match(blocks[0], /cargo test --release --locked -j 2 --workspace --exclude "\$WASM_PACKAGE"/);
  assert.match(blocks[1], /cargo test --release --locked -j 2 --workspace --exclude "\$WASM_PACKAGE"/);
  assert.match(blocks[2], /cross test --release --locked -j 2 -p "\$CRATE_NAME"/);
  for (const block of blocks.slice(0, 2)) {
    assert.match(block, /cargo build --release --locked -j 2 -p "\$C_LIBRARY_PACKAGE"/);
    assert.match(block, /capi\/tests\/smoke\.c/);
  }
  assert.match(blocks[0], /& cl /);
  assert.match(blocks[0], /arch: \$\{\{ runner\.arch == 'ARM64' && 'arm64' \|\| 'x64' \}\}/);
  for (const line of text.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /@[0-9a-f]{40} # \S/);
  }
}

test('Given the shared workflow, when checked, then every required platform and pin is present', () => {
  check(read('platform-tests.yml'));
});

test('Given broken platform contracts, when checked, then each regression is rejected', () => {
  const good = read('platform-tests.yml');
  for (const [from, to] of [
    ...machines.map((machine) => [machine, 'missing-runner']),
    ...processors.map((processor) => [`${processor}-unknown-linux-`, 'missing-target-']),
    ['ubuntu-24.04, ubuntu-24.04-arm', 'ubuntu-24.04'],
    ['ubuntu-24.04, ubuntu-24.04-arm', 'ubuntu-24.04-arm'],
    ['contents: read', 'contents: write'],
    ['fail-fast: false', 'fail-fast: true'],
    ['workflow_call:', 'workflow_dispatch:'],
    ['actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683', 'actions/checkout@v4'],
    ['name: platform-tests', 'name: ricemath-beams'],
    ['-p "$CRATE_NAME"', '--workspace'],
  ]) {
    const bad = good.replace(from, to);
    assert.notEqual(bad, good, from);
    assert.throws(() => check(bad), undefined, from);
  }
});

test('Given release CI, when read, then its only job calls the shared workflow with both triggers', () => {
  const text = read('release-ci.yml');
  assert.match(text, /^on:\n  push:\n    tags: \['v\*'\]\n  workflow_dispatch:\n/m);
  assert.match(text, /^permissions:\n  contents: read\n/m);
  assert.deepEqual([...text.matchAll(/^  ([\w-]+):$/gm)].map((m) => m[1]),
    ['push', 'workflow_dispatch', 'platforms']);
  assert.match(text, /uses: \.\/\.github\/workflows\/platform-tests\.yml/);
  assert.doesNotMatch(text, /runs-on:|steps:|secrets:/);
});

test('Given platform documentation, when read, then another repository has a pinned call example', () => {
  const docs = read('../../docs/platforms.md');
  assert.match(docs, /uses: ricemath\/ricemath-beams\/\.github\/workflows\/platform-tests\.yml@<FULL_COMMIT_SHA>/);
  for (const input of ['crate-name', 'c-library-package', 'wasm-package']) assert.ok(docs.includes(`${input}:`));
  assert.match(docs, /40-character/);
});

test('Given text and binary files, when attributes are read, then text uses LF and binaries stay binary', () => {
  const attrs = read('../.gitattributes');
  assert.match(attrs, /^\* text=auto eol=lf$/m);
  for (const extension of ['png', 'jpg', 'pdf', 'wasm', 'zip']) {
    assert.ok(attrs.includes(`*.${extension} binary`));
  }
});


test('Given relocated attributes, when Git resolves repository paths, then LF and binary rules apply', (t) => {
  const attrs = fileURLToPath(new URL('../.gitattributes', import.meta.url));
  const root = fileURLToPath(new URL('../../', import.meta.url));
  const result = spawnSync('git', ['-c', `core.attributesFile=${attrs}`,
    'check-attr', 'text', 'eol', 'diff', '--', 'src/lib.rs', 'tests/sample.png'],
  { cwd: root, encoding: 'utf8' });
  if (result.error?.code === 'ENOENT') return t.skip('git is unavailable; repository tooling check only');
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /src\/lib\.rs: text: auto/);
  assert.match(result.stdout, /src\/lib\.rs: eol: lf/);
  assert.match(result.stdout, /tests\/sample\.png: text: unset/);
  assert.match(result.stdout, /tests\/sample\.png: diff: unset/);
});

test('Given platform checkout, when Git starts, then LF and relocated attributes are configured', () => {
  const workflow = read('platform-tests.yml');
  assert.match(workflow, /GIT_CONFIG_COUNT: '3'/);
  for (const [index, key, value] of [
    [0, 'core.autocrlf', "'false'"],
    [1, 'core.eol', 'lf'],
    [2, 'core.attributesFile', '${{ github.workspace }}/.github/.gitattributes'],
  ]) {
    assert.ok(workflow.includes(`GIT_CONFIG_KEY_${index}: ${key}`));
    assert.ok(workflow.includes(`GIT_CONFIG_VALUE_${index}: ${value}`));
  }
});

function checkWheels(text) {
  assert.match(text, /^on:\n  workflow_call:\n/m);
  assert.doesNotMatch(text, /ricemath|beams|id-token:|secrets\./i);
  for (const input of ['python-package', 'c-library-package', 'replay-package', 'library-stem']) {
    assert.ok(text.includes(`      ${input}:`), input);
  }
  for (const platform of ['manylinux-x86_64', 'manylinux-aarch64', 'macos-x86_64', 'macos-arm64',
    'windows-x86_64', 'windows-arm64', 'musllinux-x86_64', 'musllinux-aarch64',
    'manylinux-i686', 'manylinux-armv7', 'manylinux-s390x', 'manylinux-riscv64', 'manylinux-ppc64le']) {
    assert.ok(text.includes(`platform: ${platform}\n`), platform);
  }
  assert.match(text, /windows-11-arm/);
  assert.match(text, /name: wheels-\$\{\{ matrix.platform \}\}/);
  assert.match(text, /name: wheels-sdist/);
  assert.match(text, /--no-binary :all:/);
  assert.match(text, /--no-build-isolation/);
  assert.match(text, /test_replay\.py/);
  assert.match(text, /--platform linux\/\$\{\{ matrix.arch \}\}/);
  assert.match(text, /python -m venv \/tmp\/wheel-venv/);
}

test('Given the shared wheel workflow, when checked, then platforms build and replay with stable artifacts', () => {
  checkWheels(read('platform-wheels.yml'));
});

test('Given wheel platform regressions, when checked, then missing coverage is rejected', () => {
  const good = read('platform-wheels.yml');
  for (const from of ['platform: manylinux-i686', 'platform: windows-arm64', 'test_replay.py',
    'name: wheels-sdist', '--no-binary :all:']) {
    assert.throws(() => checkWheels(good.replaceAll(from, 'removed')));
  }
});

test('Given the wheel caller, when read, then publishing identity and tag permissions stay fixed', () => {
  const text = read('wheels.yml');
  assert.match(text, /uses: \.\/\.github\/workflows\/platform-wheels.yml/);
  assert.match(text, /tags: \["py-v\*"\]/);
  assert.match(text, /name: publish pyrmathbeams to PyPI/);
  assert.match(text, /environment:\n      name: pypi\n      url: https:\/\/pypi.org\/p\/pyrmathbeams/);
  assert.match(text, /permissions:\n      id-token: write\n      contents: read/);
  assert.match(text, /pattern: wheels-\*/);
});
