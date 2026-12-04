import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const tools = 'c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');

function checkWorkflows(directory) {
  let files;
  try { files = readdirSync(directory); }
  catch (error) { if (error.code === 'ENOENT') return; throw error; }
  for (const file of files.filter((name) => name.endsWith('.yml'))) {
    for (const [index, line] of readFileSync(join(directory, file), 'utf8').split('\n').entries()) {
      if (!/^\s*(?:-\s*)?uses\s*:/.test(line)) continue;
      if (!/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
        throw new Error(`${file}:${index + 1}: workflow action must be pinned by full commit hash with # TAG`);
      }
    }
  }
}

if (process.argv[2] === '--check-workflows') {
  try { checkWorkflows(process.argv[3] ?? join(root, '.github/workflows')); }
  catch (error) { console.error(`gate: ERROR: ${error.message}`); process.exitCode = 1; }
} else {
  function sandbox(run) {
    const directory = mkdtempSync(join(tmpdir(), 'beams-gate-'));
    try { run(directory); } finally { rmSync(directory, { recursive: true, force: true }); }
  }

  function prerequisite({ missingTool, missingTarget, rustupFails, module, component, jsPackage, jsTool }, message) {
    sandbox((home) => {
      const bin = join(home, 'bin');
      mkdirSync(bin);
      for (const name of [...tools, 'dirname', 'eslint', 'prettier']) {
        if (name === missingTool || name === jsTool) continue;
        let body = 'exit 0';
        if (name === 'dirname') body = 'exec /usr/bin/dirname "$@"';
        if (name === 'cargo') body = component
          ? `if [[ "$1" == "${component}" ]]; then exit 9; fi\nexit 0`
          : 'echo "unexpected cargo invocation" >&2\nexit 73';
        if (name === 'rustup') body = rustupFails ? 'exit 9'
          : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
        if (name === 'perl' && module?.startsWith('Perl')) body = `[[ "$1" != "-M${module.slice(5)}" ]]`;
        if (name === 'python3' && module === 'Python pytest') body = 'exit 9';
        writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
      }
      const prefix = join(home, '.local/share/ricemath-js-tools');
      for (const name of ['@types/node', 'typescript-eslint']) {
        if (name !== jsPackage) mkdirSync(join(prefix, 'node_modules', name), { recursive: true });
      }
      const result = spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
        cwd: root, encoding: 'utf8', timeout: 5000,
        env: { HOME: home, PATH: bin, RICEMATH_JS_TOOLS: prefix, PERL5LIB: '' },
      });
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
      assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
    });
  }

  for (const missingTool of tools) {
    test(`missing tool ${missingTool} fails before cargo`, () => prerequisite(
      { missingTool }, `required tool ${missingTool} is not installed`));
  }
  for (const missingTarget of targets) {
    test(`missing target ${missingTarget}`, () => prerequisite(
      { missingTarget }, `required Rust target ${missingTarget} is not installed (rustup target add ${missingTarget})`));
  }
  test('rustup failure', () => prerequisite({ rustupFails: true }, 'cannot list installed Rust targets'));
  for (const module of ['Perl FFI::Platypus', 'Perl Test2::V0', 'Python pytest']) {
    test(`missing ${module}`, () => prerequisite({ module }, `required ${module.split(' ')[0]} module ${module.split(' ')[1]} is missing`));
  }
  for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
    test(`missing ${name} component`, () => prerequisite({ component }, `required Rust component ${name} is not installed`));
  }
  for (const jsPackage of ['@types/node', 'typescript-eslint']) {
    test(`missing ${jsPackage}`, () => prerequisite({ jsPackage }, `required JavaScript package ${jsPackage} is not installed`));
  }
  for (const jsTool of ['eslint', 'prettier']) {
    test(`missing ${jsTool}`, () => prerequisite({ jsTool }, `required tool ${jsTool} is not installed`));
  }
  for (const [label, contents, status] of [
    ['unpinned', '      - uses: actions/checkout@v4\n', 1],
    ['pinned', '      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n', 0],
    ['empty', '', 0],
  ]) {
    test(`${label} workflow actions`, () => sandbox((directory) => {
      if (contents) writeFileSync(join(directory, 'test.yml'), contents);
      const result = spawnSync(process.execPath, [fileURLToPath(import.meta.url), '--check-workflows', directory], { encoding: 'utf8', timeout: 5000 });
      assert.equal(result.status, status, result.stderr);
      if (status) assert.match(result.stderr, /workflow action must be pinned by full commit hash/);
    }));
  }
  test('absent workflow directory passes', () => sandbox((directory) => checkWorkflows(join(directory, 'absent'))));
  test('repository workflows use full action hashes', () => checkWorkflows(here));
  test('given a fresh checkout, when rustup reads its toolchain, then all gate targets are requested', () => {
    const toolchain = readFileSync(join(root, 'rust-toolchain.toml'), 'utf8');
    const declared = toolchain.match(/^targets\s*=\s*\[([^\]]*)\]/m)?.[1] ?? '';
    const requested = [...declared.matchAll(/"([^"]+)"/g)].map((match) => match[1]);
    assert.deepEqual(requested.toSorted(), targets.toSorted());
  });
  test('CI runs setup, regression tests, then the gate directly', () => {
    const workflow = readFileSync(join(here, 'release-ci.yml'), 'utf8');
    const gateJob = workflow.split('\n  gate:\n')[1].split('\n  native:\n')[0];
    assert.match(gateJob, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
    assert.doesNotMatch(gateJob, /tee |gate\.log|tail /);
  });
  test('given CI and a checkout, when selecting Rust, then both use the same pinned release', () => {
    const toolchain = readFileSync(join(root, 'rust-toolchain.toml'), 'utf8');
    const channel = toolchain.match(/^channel\s*=\s*"([^"]+)"/m)?.[1];
    assert.match(channel ?? '', /^\d+\.\d+\.\d+$/, 'pin the checkout to a Rust release');
    const workflow = readFileSync(join(here, 'release-ci.yml'), 'utf8');
    const releases = [...workflow.matchAll(/^\s+toolchain:\s*(\S+)\s*$/gm)].map((match) => match[1]);
    assert.ok(releases.length > 0, 'CI declares its Rust release');
    for (const release of releases) assert.equal(release, channel, 'CI and checkout Rust releases agree');
  });
  test('only repository-file guards can skip gate steps', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const skips = gate.split('\n').filter((line) => line.includes('SKIPPED'));
    assert.ok(skips.length > 0);
    for (const line of skips) {
      assert.match(line, /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:manifest\.xml|tools\/addin\.mjs) is not present)/);
    }
    assert.doesNotMatch(gate, /\bhave(?:_go|_xll)?\b|CGO_ENABLED=0 go test/);
  });
}
