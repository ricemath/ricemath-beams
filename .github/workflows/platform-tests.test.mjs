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
  const jobs = text.split(/^  (?:native|linux|sdist):$/m).slice(1);
  assert.equal(jobs.length, 3);
  for (const job of jobs) {
    assert.match(job, /test_replay\.py/);
    assert.match(job, /--no-deps --no-index|--no-binary :all:/);
    assert.match(job, /if-no-files-found: error/);
  }
  assert.match(jobs[0], /PyO3\/maturin-action@[0-9a-f]{40}/);
  assert.match(jobs[1], /maturin build --release --locked/);
  assert.match(jobs[1], /qemu-user-static binfmt-support/);
  for (const line of text.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /@[0-9a-f]{40} # \S/);
  }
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

test('Given the source backend, when the archive is completed, then sources replace binaries and pip uses the hook', () => {
  const workflow = read('platform-wheels.yml');
  const backend = workflow.split("<<'PY_BACKEND'\n")[1].split('          PY_BACKEND\n')[0]
    .split('\n').map((line) => line.slice(10)).join('\n');
  const result = spawnSync('python3', ['-c', `
import io, os, pathlib, tarfile, tempfile
namespace = {'__name__': 'backend_contract'}
exec(${JSON.stringify(backend)}, namespace)
with tempfile.TemporaryDirectory() as tmp:
    root = pathlib.Path(tmp)
    original = pathlib.Path.cwd()
    try:
        os.chdir(root)
        pathlib.Path('Cargo.toml').write_text('[workspace]\\nmembers = ["capi", "wasm"]\\n')
        for member in ('capi', 'wasm'):
            pathlib.Path(member, 'src').mkdir(parents=True)
            pathlib.Path(member, 'Cargo.toml').write_text('[package]\\nname = "' + member + '"\\n')
            pathlib.Path(member, 'src', 'lib.rs').write_text('// source\\n')
        pathlib.Path('backend.py').write_text(${JSON.stringify(backend)})
        namespace['__file__'] = str(root / 'backend.py')
        with tarfile.open('source.tar.gz', 'w:gz') as archive:
            for name, data in [('package/pyproject.toml', b'[build-system]\\nbuild-backend = "maturin"\\n'),
                               ('package/pkg/_lib/old.so', b'old binary')]:
                entry = tarfile.TarInfo(name)
                entry.size = len(data)
                archive.addfile(entry, io.BytesIO(data))
        namespace['complete_sdist']('source.tar.gz')
        with tarfile.open('source.tar.gz') as archive:
            names = archive.getnames()
            assert 'package/capi/src/lib.rs' in names
            assert 'package/wasm/src/lib.rs' in names
            assert 'package/wheel_backend.py' in names
            assert not any('/_lib/' in name for name in names)
            config = archive.extractfile('package/pyproject.toml').read()
            assert b'build-backend = "wheel_backend"' in config
            assert b'backend-path = ["."]' in config
        calls = []
        pathlib.Path('pyproject.toml').write_text('[tool.maturin]\\npython-packages = ["pkg"]\\n')
        pathlib.Path('capi/Cargo.toml').write_text('[package]\\nname = "sample-capi"\\n')
        target = pathlib.Path('target/source-capi/release')
        target.mkdir(parents=True)
        library = 'sample_capi.dll' if os.name == 'nt' else 'libsample_capi.dylib' if __import__('sys').platform == 'darwin' else 'libsample_capi.so'
        (target / library).write_bytes(b'compiled library')
        pathlib.Path('wheels').mkdir()
        pathlib.Path('wheels/sample.whl').write_bytes(b'wheel')
        def run(command, check):
            assert check
            calls.append(command)
        namespace['subprocess'].run = run
        assert namespace['build_wheel'](str(root / 'wheels')) == 'sample.whl'
        assert pathlib.Path('pkg/_lib', library).read_bytes() == b'compiled library'
        assert calls[0][0:2] == ['cargo', 'build']
        assert '--locked' in calls[0] and calls[0][-1] == 'sample-capi'
        assert calls[1][0:2] == ['maturin', 'build']
    finally:
        os.chdir(original)
`], { encoding: 'utf8', timeout: 5000 });
  assert.notEqual(result.error?.code, 'ENOENT', 'Python is required for source-backend checks');
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

test('Given Python platform documentation, when read, then every distribution and excluded runtime has a state', () => {
  const text = read('../../docs/platforms.md');
  for (const platform of ['manylinux-x86_64', 'manylinux-aarch64', 'macos-x86_64', 'macos-arm64',
    'windows-x86_64', 'windows-arm64', 'musllinux-x86_64', 'musllinux-aarch64',
    'manylinux-i686', 'manylinux-armv7', 'manylinux-s390x', 'manylinux-riscv64', 'manylinux-ppc64le']) {
    assert.ok(text.includes(`| \`${platform}\` |`), platform);
  }
  assert.match(text, /Free-threaded CPython.*No build.*without abi3/);
  assert.match(text, /Pyodide.*No build.*Emscripten/);
  assert.match(text, /platform-wheels.yml@<FULL_COMMIT_SHA>/);
});
