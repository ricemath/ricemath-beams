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
    ['actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1', 'actions/checkout@v4'],
    ['name: platform-tests', 'name: ricemath-beams'],
    ['-p "$CRATE_NAME"', '--workspace'],
  ]) {
    const bad = good.replace(from, to);
    assert.notEqual(bad, good, from);
    assert.throws(() => check(bad), undefined, from);
  }
});

test('Given release CI, when read, then it holds its own jobs with both triggers', () => {
  const text = read('release-ci.yml');
  assert.match(text, /^on:\n  push:\n    tags: \['v\*'\]\n  workflow_dispatch:\n/m);
  assert.match(text, /^permissions:\n  contents: read\n/m);
  const jobs = text.slice(text.indexOf('\njobs:'));
  assert.deepEqual([...jobs.matchAll(/^  ([\w-]+):$/gm)].map((m) => m[1]), ['native', 'musl', 'emulated']);
  assert.doesNotMatch(text, /^\s*(?:-\s*)?uses: ricemath\//m);
  assert.doesNotMatch(text, /secrets:/);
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

const wheelPlatforms = ['manylinux-x86_64', 'manylinux-aarch64', 'macos-x86_64', 'macos-arm64',
  'windows-x86_64', 'windows-arm64', 'musllinux-x86_64', 'musllinux-aarch64', 'manylinux-i686',
  'manylinux-armv7', 'manylinux-s390x', 'manylinux-riscv64', 'manylinux-ppc64le'];

function maturinOnly(text) {
  return text.split(/^  (?:sdist|freethreaded|pyodide|ctypes):$/m)[0];
}

function checkWheelWorkflow(text) {
  assert.match(text, /^on:\n  workflow_call:\n/m);
  assert.match(text, /^permissions:\n  contents: read\n/m);
  assert.doesNotMatch(text, /secrets|contents: write|id-token:/);
  assert.doesNotMatch(text, /ricemath|beams/i);
  for (const input of ['python-package', 'c-library-package', 'replay-package', 'library-stem', 'replay-results-variable']) {
    assert.match(text, new RegExp(`^      ${input}:$`, 'm'));
  }
  const jobs = maturinOnly(text).split(/^  (?:native|musl|emulated):$/m).slice(1);
  assert.equal(jobs.length, 3);
  for (const job of jobs) {
    assert.match(job, /fail-fast: false/);
    assert.match(job, /maturin-action/);
    assert.match(job, /test_replay\.py/);
    assert.match(job, /name: wheels-\$\{\{ matrix\.platform \}\}/);
  }
  // The maturin jobs come first; the ctypes job after them has the same native matrix.
  const [maturinPart, ctypesPart] = text.split(/^  ctypes:$/m);
  assert.ok(ctypesPart, 'ctypes job');
  assert.doesNotMatch(ctypesPart, /maturin/);
  assert.match(ctypesPart, /inputs\.package-kind == 'ctypes'/);
  assert.match(ctypesPart, /python -m build/);
  assert.match(ctypesPart, /--no-deps --no-index wheelhouse/);
  for (const platform of wheelPlatforms) assert.ok(maturinPart.includes(`platform: ${platform},`), platform);
  for (const platform of wheelPlatforms.slice(0, 6)) assert.ok(ctypesPart.includes(`platform: ${platform},`), platform);
  assert.ok(text.includes('windows-11-arm'));
  assert.match(jobs[1], /musllinux_1_2/);
  assert.match(jobs[2], /binfmt/);
  for (const line of text.split('\n').filter((l) => /^\s*(?:-\s*)?uses:/.test(l))) {
    assert.match(line, /@[0-9a-f]{40} # \S/);
  }
}

test('Given platform-wheels.yml, when read, then each platform has a build and a replay test and no library name', () => {
  checkWheelWorkflow(read('platform-wheels.yml'));
});

test('Given broken wheel contracts, when checked, then missing platforms, replay jobs and artifact names fail', () => {
  const good = read('platform-wheels.yml');
  for (const [from, to] of [
    ...wheelPlatforms.map((platform) => [`platform: ${platform},`, 'platform: missing,']),
    ['workflow_call:', 'workflow_dispatch:'],
    ['python-package:', 'missing-package:'],
    ['contents: read', 'contents: write'],
    ['name: platform-wheels', 'name: library-beams'],
    ['musllinux_1_2', 'auto'],
    ['binfmt', 'missing-emulator'],
    ...['native', 'musl', 'emulated'].flatMap((job) => [
      [`  ${job}:`, `  missing-${job}:`],
    ]),
  ]) {
    const bad = good.replace(from, to);
    assert.notEqual(bad, good, from);
    assert.throws(() => checkWheelWorkflow(bad), undefined, from);
  }
  const jobs = good.split(/^  (?:native|musl|emulated):$/m);
  for (let i = 1; i < jobs.length; i++) {
    for (const [from, to] of [
      ['test_replay.py', 'missing_replay.py'],
      ['name: wheels-${{ matrix.platform }}', 'name: colliding-wheels'],
      ['maturin-action', 'missing-builder'],
      ['fail-fast: false', 'fail-fast: true'],
    ]) {
      const broken = jobs.map((job, index) => index === i ? job.replace(from, to) : job);
      // Restore job keys removed by splitting so only the chosen contract changes.
      const bad = broken[0] + broken.slice(1).map((job, index) =>
        `  ${['native', 'musl', 'emulated'][index]}:${job}`).join('');
      assert.throws(() => checkWheelWorkflow(bad), undefined, `${i}: ${from}`);
    }
  }
});

test('Given wheels.yml, when read, then it calls platform-wheels and publish needs that call', () => {
  const text = read('wheels.yml');
  assert.match(text, /^    uses: \.\/\.github\/workflows\/platform-wheels\.yml$/m);
  assert.doesNotMatch(text, /^\s*(?:-\s*)?uses: ricemath\//m);
  assert.match(text, /^on:\n  push:\n    tags: \["py-v\*"\]\n  workflow_dispatch:\n/m);
  assert.match(text, /python-package: pyrmathbeams\n/);
  assert.match(text, /c-library-package: ricemath-beams-capi\n/);
  assert.match(text, /replay-results-variable: RICEMATH_BEAMS_RESULTS\n/);
  assert.match(text, /library-stem: ricemath_beams_capi\n/);
  const publish = text.slice(text.indexOf('  publish:'));
  assert.match(publish, /^  publish:\n    name: publish pyrmathbeams to PyPI\n    needs: \[wheels, pyodide\]\n    if: startsWith\(github\.ref, 'refs\/tags\/py-v'\)\n/);
  assert.match(publish, /environment:\n      name: pypi\n      url: https:\/\/pypi\.org\/p\/pyrmathbeams\n/);
  assert.match(publish, /permissions:\n      id-token: write\n      contents: read\n/);
  assert.match(publish, /pattern: wheels-\*\n          merge-multiple: true/);
  assert.match(publish, /pattern: extra-\*\n          merge-multiple: true/);
});

test('Given docs/platforms.md, when read, then each Python platform has a state', () => {
  const docs = read('../../docs/platforms.md');
  assert.ok(docs.includes('## Python wheels'));
  for (const platform of wheelPlatforms) {
    assert.ok(docs.split('\n').some((line) => line.startsWith(`| \`${platform}\` |`)
      && line.endsWith('| release 0.2.0 |')), platform);
  }
  assert.match(docs, /platform-wheels\.yml@<FULL_COMMIT_SHA>/);
  assert.match(docs, /### Left out/);
});


test('Given wheel replay jobs, when inspected, then every clean environment receives the caller replay variable', () => {
  const text = read('platform-wheels.yml');
  assert.match(text, /REPLAY_RESULTS_VARIABLE: \$\{\{ inputs\.replay-results-variable \}\}/);
  assert.match(text, /CARGO_BUILD_JOBS: '2'/);
  const jobs = text.split(/^  (?:native|musl|emulated):$/m).slice(1);
  for (const job of jobs) {
    assert.match(job, /(?:env|export) "\$REPLAY_RESULTS_VARIABLE=/);
    assert.match(job, /python.*-m venv/);
    assert.match(job, /--no-deps --no-index/);
    assert.match(job, /cd (?:wheel-run|\/run-clean)/);
    assert.match(job, /if-no-files-found: error/);
  }
  assert.match(read('wheels.yml'), /replay-results-variable: RICEMATH_BEAMS_RESULTS/);
});


test('Given native wheel builds, when architectures differ, then the C library and wheel use the same explicit Rust target', () => {
  const native = read('platform-wheels.yml').split('\n  musl:')[0];
  for (const target of ['x86_64-unknown-linux-gnu', 'aarch64-unknown-linux-gnu',
    'x86_64-apple-darwin', 'aarch64-apple-darwin', 'x86_64-pc-windows-msvc',
    'aarch64-pc-windows-msvc']) assert.ok(native.includes(`target: ${target},`), target);
  assert.match(native, /target: \$\{\{ matrix\.target \}\}/);
  assert.match(native, /cargo build[^\n]+--target "\$RUST_TARGET"/);
  assert.match(native, /target\/\$RUST_TARGET\/release\/\$library/);
  assert.match(native, /target\/manylinux\/\$\{\{ matrix\.target \}\}\/release/);
});

function checkMaven(text) {
  assert.match(text, /^on:\n  push:\n    tags: \['v\*'\]\n  workflow_dispatch:/m);
  const publish = text.split('\n  publish:\n')[1];
  assert.ok(publish);
  assert.match(publish, /needs: \[assemble, replay\]/);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /Missing Maven Central secret/);
  assert.match(publish, /already on Maven Central/);
  assert.match(publish, /api\/v1\/publisher\/upload/);
  // Maven jars cover the baseline C targets; the Windows ARM64 and processor-level archives are C-only.
  const targets = read('c-release.yml').split(/^ +- target: /m).slice(1)
    .filter((entry) => /level: baseline/.test(entry.split('\n').slice(0, 6).join('\n')))
    .map((entry) => entry.split('\n')[0].trim())
    .filter((target) => target !== 'aarch64-pc-windows-msvc');
  assert.deepEqual([...text.matchAll(/- target: (\S+)/g)].map((m) => m[1]), targets);
  assert.match(text, /needs: assemble/);
  assert.match(text, /com\.ricemath\.beams\.ReplayTest/);
  assert.match(text, /env -u RICEMATH_BEAMS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH/);
  assert.doesNotMatch(text, /^\s*(?:-\s*)?uses: (?:ricemath\/|\.\/)/m);
  for (const line of text.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /@[0-9a-f]{40} # \S/);
  }
}

test('Given maven.yml, when checked, then native jars replay before a tag-only guarded publication', () => {
  checkMaven(read('maven.yml'));
});

test('Given broken Maven release contracts, when checked, then regressions fail', () => {
  const good = read('maven.yml');
  for (const [from, to] of [
    ["github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')", 'true'],
    ['environment: maven-central', 'environment: other'],
    ['needs: [assemble, replay]', 'needs: assemble'],
    ['aarch64-apple-darwin', 'missing-platform'],
    ['com.ricemath.beams.ReplayTest', 'missing.ReplayTest'],
    ['Missing Maven Central secret', 'ignored secret'],
    ['already on Maven Central', 'overwrite version'],
    ['actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1', 'actions/checkout@main'],
  ]) {
    const bad = good.replace(from, to);
    assert.notEqual(good, bad);
    assert.throws(() => checkMaven(bad), undefined, from);
  }
});

// Run the publication guards with a fake HTTP response; these tests cannot upload a bundle.
function publishGuard(mode, tag = 'v0.2.0', credentials = false) {
  const workflow = read('maven.yml');
  const script = workflow.split("          python3 - <<'PY'\n").at(-1).split('\n          PY')[0].replace(/^          /gm, '');
  const prelude = `
import io, os, tempfile, urllib.request, urllib.error
from pathlib import Path
context = tempfile.TemporaryDirectory()
os.chdir(context.name)
Path('dist').mkdir()
Path('dist/pom.xml').write_text(${JSON.stringify(read('../../java/pom.xml'))})
def fake_open(request, **kwargs):
    if not isinstance(request, str):
        raise AssertionError('Publication is forbidden in this test')
    if ${JSON.stringify(mode)} == 'existing':
        return io.BytesIO(b'published')
    raise urllib.error.HTTPError(request, 404 if ${JSON.stringify(mode)} == 'missing' else 503, 'test response', {}, None)
urllib.request.urlopen = fake_open
`;
  const version = read('../../java/pom.xml').match(/<version>([^<]+)<\/version>/)[1];
  return spawnSync('python3', ['-I', '-c', prelude + '\n' + script], {
    encoding: 'utf8', timeout: 3000,
    env: { PATH: process.env.PATH, GITHUB_REF_NAME: tag.replace('0.2.0', version),
      CENTRAL_USERNAME: credentials ? 'unused-test-user' : '', CENTRAL_PASSWORD: '', SIGNING_KEY: '', SIGNING_PASSPHRASE: '' },
  });
}

test('Given an existing Central version, when publication runs without secrets, then it exits without upload', () => {
  const result = publishGuard('existing');
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /already on Maven Central; nothing to publish/);
});

test('Given an unpublished Central version, when a secret is absent, then publication names the missing secret', () => {
  for (const credentials of [false, true]) {
    const result = publishGuard('missing', 'v0.2.0', credentials);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, new RegExp(`Missing Maven Central secret: CENTRAL_${credentials ? 'PASSWORD' : 'USERNAME'}`));
  }
});

test('Given an incorrect tag or Central outage, when publication runs, then it stops before signing or upload', () => {
  const tag = publishGuard('existing', 'v999.0.0');
  assert.notEqual(tag.status, 0);
  assert.match(tag.stderr, /Tag must equal v plus the POM version/);
  const outage = publishGuard('outage');
  assert.notEqual(outage.status, 0);
  assert.match(outage.stderr, /503/);
});

test('Given Maven metadata, when the gate validates correct and broken fields, then only the complete matching POM passes', () => {
  const good = read('../../java/pom.xml');
  const version = good.match(/<version>([^<]+)<\/version>/)[1];
  const gate = read('../../tools/gate.sh');
  const script = gate.split("<<'PY_JAVA_POM'\n")[1].split('\nPY_JAVA_POM')[0];
  for (const [label, pom, status] of [
    ['valid POM', good, 0],
    ['version mismatch', good.replace(`<version>${version}</version>`, '<version>999.0.0</version>'), 1],
    ['missing developer', good.replace('<name>Kevin J. Rice</name>', ''), 1],
    ['missing SCM', good.replace(/<scm>[\s\S]*?<\/scm>/, ''), 1],
    ['missing license', good.replace('<name>MIT</name>', ''), 1],
    ['missing sources', good.replace('<goal>jar-no-fork</goal>', ''), 1],
    ['dependency added', good.replace('</project>', '<dependencies><dependency><groupId>other</groupId></dependency></dependencies></project>'), 1],
    ['malformed XML', good.replace('</project>', ''), 1],
  ]) {
    const prelude = `
import os, tempfile
from pathlib import Path
context = tempfile.TemporaryDirectory()
os.chdir(context.name)
Path('java').mkdir()
Path('java/pom.xml').write_text(${JSON.stringify(pom)})
Path('Cargo.toml').write_text(${JSON.stringify(read('../../Cargo.toml'))})
`;
    const result = spawnSync('python3', ['-I', '-c', prelude + '\n' + script], { encoding: 'utf8', timeout: 3000 });
    assert.equal(result.status, status, `${label}: ${result.stderr}`);
  }
});
