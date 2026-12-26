import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const tools = 'R Rscript c++ cargo cc cobc clang-tidy cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 qemu-aarch64 aarch64-linux-gnu-gcc ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu'];
const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');

// One time limit for every child process of this check. A busy computer can need more than
// seconds to start a process, so the limit is one minute. A child stopped by the limit fails
// with a message that names the limit and the command.
const CHILD_TIMEOUT_MS = 60000;
function spawnChild(file, args, options = {}, limit = CHILD_TIMEOUT_MS) {
  const result = spawnSync(file, args, { ...options, timeout: limit });
  if (result.error?.code === 'ETIMEDOUT' || (result.status === null && result.signal)) {
    throw new Error(`time limit of ${limit} ms reached running ${[file, ...args].join(' ')}`);
  }
  return result;
}

// Named test of the limit itself: a child that outlives a 200 ms limit must be reported with the limit and the command.
test('given a child that outlives its limit, when run, then the message names the limit and the command', () => {
  assert.throws(() => spawnChild(process.execPath, ['-e', 'setTimeout(() => {}, 10000)'], { encoding: 'utf8' }, 200),
    /time limit of 200 ms reached running .*node/);
});
test('no child process of this check has a time limit under 60000 ms', () => {
  const source = readFileSync(fileURLToPath(import.meta.url), 'utf8');
  for (const [, limit] of source.matchAll(/timeout: (\d+)/g)) assert.ok(Number(limit) >= 60000, `timeout ${limit} ms`);
  assert.equal(CHILD_TIMEOUT_MS, 60000);
});

function checkWorkflows(directory) {
  let files;
  try { files = readdirSync(directory); }
  catch (error) { if (error.code === 'ENOENT') return; throw error; }
  for (const file of files.filter((name) => name.endsWith('.yml'))) {
    for (const [index, line] of readFileSync(join(directory, file), 'utf8').split('\n').entries()) {
      if (!/^\s*(?:-\s*)?uses\s*:/.test(line)) continue;
      if (/^    uses: \.\/\.github\/workflows\/[\w-]+\.yml$/.test(line)) continue;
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
      const result = spawnChild('/bin/bash', [join(root, 'tools/gate.sh')], {
        cwd: root, encoding: 'utf8', timeout: CHILD_TIMEOUT_MS,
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
    ['pinned', '      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n', 0],
    ['local workflow', '    uses: ./.github/workflows/platform-tests.yml\n', 0],
    ['unpinned remote workflow', '    uses: owner/repo/.github/workflows/tests.yml@main\n', 1],
    ['empty', '', 0],
  ]) {
    test(`${label} workflow actions`, () => sandbox((directory) => {
      if (contents) writeFileSync(join(directory, 'test.yml'), contents);
      const result = spawnChild(process.execPath, [fileURLToPath(import.meta.url), '--check-workflows', directory], { encoding: 'utf8', timeout: CHILD_TIMEOUT_MS });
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
    const workflow = readFileSync(join(here, 'ci.yml'), 'utf8');
    const gateJob = workflow.split('\n  gate:\n')[1];
    assert.match(gateJob, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
    assert.doesNotMatch(gateJob, /tee |gate\.log|tail /);
  });
  test('given CI and a checkout, when selecting Rust, then both use the same pinned release', () => {
    const toolchain = readFileSync(join(root, 'rust-toolchain.toml'), 'utf8');
    const channel = toolchain.match(/^channel\s*=\s*"([^"]+)"/m)?.[1];
    assert.match(channel ?? '', /^\d+\.\d+\.\d+$/, 'pin the checkout to a Rust release');
    const workflow = readFileSync(join(here, 'platform-tests.yml'), 'utf8');
    const releases = [...workflow.matchAll(/^\s+toolchain:\s*(\S+)\s*$/gm)].map((match) => match[1]);
    assert.ok(releases.length > 0, 'CI declares its Rust release');
    for (const release of releases) assert.equal(release, channel, 'CI and checkout Rust releases agree');
  });
  test('only repository-file guards can skip gate steps', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const skips = gate.split('\n').filter((line) => line.includes('SKIPPED'));
    assert.ok(skips.length > 0);
    for (const line of skips) {
      assert.match(line, /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:manifest\.xml|tools\/addin\.mjs) is not present|gprbuild|gnatformat|gnatcheck|gnatprove|AUnit|ricemath-core 0\.1\.3 is not on crates\.io yet)/);
    }
    assert.doesNotMatch(gate, /\bhave(?:_go|_xll)?\b|CGO_ENABLED=0 go test/);
  });
}

// Check that a setup text installs everything a gate text requires. Returns a list of problems.
const provided = 'ci';
const installedBy = {
  R: 'r-base', Rscript: 'r-base', 'c++': 'build-essential', cc: 'build-essential', 'g++': 'build-essential', gcc: 'build-essential',
  'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', cargo: provided, rustup: provided, node: provided, go: provided, dotnet: provided,
  gofumpt: 'gofumpt@', goimports: 'goimports@', 'golangci-lint': 'golangci-lint', staticcheck: 'staticcheck@',
  mh_lint: 'miss_hit', mh_metric: 'miss_hit', mh_style: 'miss_hit', maturin: 'maturin==',
  mkoctfile: 'octave-dev', octave: ' octave ', perl: provided, perlcritic: 'libperl-critic-perl',
  perltidy: 'Perl::Tidy@', podchecker: provided, prove: provided, python3: provided, ruff: 'ruff==',
  tsc: 'typescript@', wine: 'wine', 'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64',
  eslint: 'eslint@', prettier: 'prettier@',
  cobc: 'gnucobol', gfortran: 'gfortran', fpm: 'FPM_VERSION=',
  kotlinc: 'KOTLIN_VERSION=', php: 'php-cli', swift: provided,
  'qemu-aarch64': 'qemu-user', 'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu',
};
function gateNeeds(gate) {
  const names = new Set();
  for (const match of gate.matchAll(/^for \w+ in ([^;\n]+); do(?:\n\s*|\s+)require_tool "\$\w+"/gm)) {
    match[1].split(' ').forEach((name) => names.add(name));
  }
  for (const match of gate.matchAll(/^\s*require_tool ([\w+.-]+)\s*$/gm)) names.add(match[1]);
  for (const match of gate.matchAll(/command -v (\w+) [^\n]*required tool/g)) names.add(match[1]);
  const targets = new Set();
  for (const match of gate.matchAll(/^for target in ([^;\n]+); do/gm)) match[1].split(' ').forEach((name) => targets.add(name));
  return { names: [...names], targets: [...targets] };
}
function checkSetup(gate, setup, locks) {
  const problems = [];
  const { names, targets: needed } = gateNeeds(gate);
  for (const name of names) {
    const text = installedBy[name];
    if (!text) problems.push(`tool ${name} has no table entry`);
    else if (text !== provided && !` ${setup} `.includes(text)) problems.push(`tool ${name}: setup lacks ${text}`);
  }
  const line = setup.split('\n').find((row) => row.startsWith('rustup target add')) ?? '';
  for (const target of needed) if (!line.split(' ').includes(target)) problems.push(`target ${target} not added`);
  for (const lock of locks) {
    const folder = dirname(lock);
    const direct = setup.includes(`--manifest-path ${folder}/Cargo.toml`);
    const loop = setup.includes("git ls-files '*Cargo.lock'") && setup.includes('--manifest-path "$folder/Cargo.toml"');
    if (folder !== '.' && !direct && !loop) problems.push(`lock ${lock} is not fetched`);
    if (folder === '.' && !loop && !/^cargo fetch --locked$/m.test(setup)) problems.push(`lock ${lock} is not fetched`);
  }
  if (/apt-get install[^\n]* perltidy( |$)/.test(setup)) problems.push('apt package perltidy');
  if (!setup.includes('Perl::Tidy@20260826')) problems.push('Perl::Tidy@20260826 missing');
  return problems;
}
if (process.argv[2] !== '--check-workflows') {
  const realGate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
  const realSetup = readFileSync(join(here, 'gate-setup.sh'), 'utf8');
  const git = spawnSync('git', ['ls-files', '*Cargo.lock'], { cwd: root, encoding: 'utf8' });
  const gitMissing = git.error?.code === 'ENOENT';
  if (!gitMissing) assert.equal(git.status, 0, git.stderr ?? git.error?.message);
  const realLocks = gitMissing ? [] : git.stdout.split('\n').filter(Boolean);
  test('given gate.sh and gate-setup.sh, when compared, then setup covers every tool, target, lock and Perl::Tidy', { skip: gitMissing ? 'repository lock checks require git, which is not installed' : false }, () => {
    assert.ok(gateNeeds(realGate).names.length > 20);
    assert.ok(realLocks.includes('python/pyo3/Cargo.lock'));
    assert.deepEqual(checkSetup(realGate, realSetup, realLocks), []);
  });
  test('given a gate that requires an unlisted tool, when checked, then it fails', () => {
    const problems = checkSetup(realGate.replace('for tool in R Rscript', 'for tool in frobnicate R Rscript'), realSetup, realLocks);
    assert.ok(problems.includes('tool frobnicate has no table entry'), problems.join());
  });
  test('given a setup without the pyo3 fetch, when checked, then it fails', { skip: gitMissing ? 'repository lock checks require git, which is not installed' : false }, () => {
    const setup = realSetup.replace(/for lock in[\s\S]*?done\n/, 'cargo fetch --locked\n');
    assert.ok(checkSetup(realGate, setup, realLocks).includes('lock python/pyo3/Cargo.lock is not fetched'));
  });
  test('given a setup with apt perltidy, when checked, then it fails', () => {
    const problems = checkSetup(realGate, realSetup.replace('cpanminus', 'perltidy'), realLocks);
    assert.ok(problems.includes('apt package perltidy'));
  });
  test('given a setup without a required target or tool text, when checked, then it fails', () => {
    const problems = checkSetup(realGate, realSetup.replace('wasm32-unknown-unknown', '').replace('cppcheck', ''), realLocks);
    assert.ok(problems.includes('target wasm32-unknown-unknown not added'));
    assert.ok(problems.includes('tool cppcheck: setup lacks cppcheck'));
  });
}

// Exercise the actual gate step against isolated metadata copies.
function releaseFiles(citation, zenodo) {
  const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
  const label = 'step "release files: CITATION.cff and .zenodo.json"';
  const start = gate.indexOf(label);
  assert.ok(start >= 0, 'gate contains the release files step');
  const script = gate.slice(start + label.length).split('\nstep ')[0];
  const directory = mkdtempSync(join(tmpdir(), 'beams-release-'));
  try {
    writeFileSync(join(directory, 'CITATION.cff'), citation);
    writeFileSync(join(directory, '.zenodo.json'), zenodo);
    return spawnChild('/bin/bash', ['-ec', script], {
      cwd: directory, encoding: 'utf8', timeout: CHILD_TIMEOUT_MS,
    });
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

if (process.argv[2] !== '--check-workflows') {
  test('given release files, when the gate validates them, then blank owner fields pass', () => {
    const result = releaseFiles(readFileSync(join(root, 'CITATION.cff'), 'utf8'),
      readFileSync(join(root, '.zenodo.json'), 'utf8'));
    assert.equal(result.status, 0, result.stdout + result.stderr);
  });
  for (const file of ['CITATION.cff', '.zenodo.json']) {
    test(`given a filled doi in ${file}, when the gate validates it, then it fails`, () => {
      let citation = readFileSync(join(root, 'CITATION.cff'), 'utf8');
      const zenodo = JSON.parse(readFileSync(join(root, '.zenodo.json'), 'utf8'));
      if (file === 'CITATION.cff') citation += '\ndoi: "10.example/filled"\n';
      else zenodo.doi = '10.example/filled';
      const result = releaseFiles(citation, JSON.stringify(zenodo));
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.match(result.stderr, /doi/);
    });
  }
  test('given explicit empty CFF owner fields, when validated, then they pass', () => {
    const citation = readFileSync(join(root, 'CITATION.cff'), 'utf8')
      + '\norcid: ""\ndoi: ""\ndate-released: ""\n';
    const result = releaseFiles(citation, readFileSync(join(root, '.zenodo.json'), 'utf8'));
    assert.equal(result.status, 0, result.stderr);
  });
  for (const field of ['orcid', 'doi', 'date-released']) {
    for (const value of ['"filled"', '']) {
      test(`given CFF ${field} value ${JSON.stringify(value)}, when validated, then it fails`, () => {
        const citation = readFileSync(join(root, 'CITATION.cff'), 'utf8')
          + `\n  ${field}: ${value}\n`;
        const result = releaseFiles(citation, readFileSync(join(root, '.zenodo.json'), 'utf8'));
        assert.equal(result.status, 1, result.stderr);
        assert.ok(result.stderr.includes(field), result.stderr);
      });
    }
  }
  for (const [label, change] of [
    ['title mismatch', (data) => { data.title = 'other'; }],
    ['wrong license', (data) => { data.license = 'other'; }],
    ['publication date', (data) => { data.publication_date = 'filled'; }],
    ['creator orcid', (data) => { data.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' }); }],
    ['missing doi', (data) => { delete data.doi; }],
    ['null doi', (data) => { data.doi = null; }],
  ]) {
    test(`given Zenodo ${label}, when validated, then it fails`, () => {
      const data = JSON.parse(readFileSync(join(root, '.zenodo.json'), 'utf8'));
      change(data);
      const result = releaseFiles(readFileSync(join(root, 'CITATION.cff'), 'utf8'), JSON.stringify(data));
      assert.equal(result.status, 1, result.stderr);
      assert.match(result.stderr, /gate: ERROR: release files:/);
    });
  }
  test('given malformed Zenodo JSON, when validated, then it fails', () => {
    const result = releaseFiles(readFileSync(join(root, 'CITATION.cff'), 'utf8'), '{');
    assert.equal(result.status, 1, result.stderr);
  });
  test('given the gate workflow, when read, then push and pull requests run the pinned gate steps', () => {
    const workflow = readFileSync(join(here, 'ci.yml'), 'utf8');
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\nconcurrency:\n {2}group: gate-\$\{\{ github\.ref \}\}\n {2}cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
    assert.match(workflow, /permissions:\n  contents: read/);
    assert.match(workflow, /runs-on: ubuntu-24\.04/);
    assert.match(workflow, /run: rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt[\s\S]*run: rustup default 1\.100\.1/);
    assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
    assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
    checkWorkflows(here);
  });
}

// Run the crates.io package step of the gate in a temporary folder with a stub cargo.
function packageStep(listing, status = 0) {
  const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
  const label = 'step "crates.io package: file list and size"';
  const start = gate.indexOf(label);
  assert.ok(start >= 0, 'gate contains the crates.io package step');
  const script = gate.slice(start + label.length).split('\nstep ')[0];
  const directory = mkdtempSync(join(tmpdir(), 'beams-package-'));
  try {
    const bin = join(directory, 'bin');
    mkdirSync(bin);
    writeFileSync(join(directory, 'list.txt'), listing.join('\n') + '\n');
    writeFileSync(join(bin, 'cargo'), `#!/bin/bash\ncat "${join(directory, 'list.txt')}"\nexit ${status}\n`, { mode: 0o755 });
    return spawnChild('/bin/bash', ['-ec', script], {
      cwd: directory, encoding: 'utf8', timeout: CHILD_TIMEOUT_MS,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

// The package list of this repository, from cargo itself (no network, no build).
function repositoryList() {
  const cargo = join(process.env.HOME ?? '', '.cargo/bin');
  const result = spawnChild('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
    cwd: root, encoding: 'utf8', timeout: CHILD_TIMEOUT_MS,
    env: { ...process.env, PATH: `${process.env.PATH}:${cargo}` },
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split('\n').filter((line) => line.trim());
}

if (process.argv[2] !== '--check-workflows') {
  test('given the package list of this repository, when the gate checks it, then it passes', () => {
    const result = packageStep(repositoryList());
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
  });
  test('given an extra path tools/gate.sh, when the gate checks the package, then it fails and names it', () => {
    const result = packageStep([...repositoryList(), 'tools/gate.sh']);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: crates\.io package: path not allowed in the package: tools\/gate\.sh/);
  });
  test('given a package without LICENSE-MIT, when the gate checks it, then it fails', () => {
    const result = packageStep(repositoryList().filter((path) => path !== 'LICENSE-MIT'));
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /required path missing from the package: LICENSE-MIT/);
  });
  test('given a cargo that exits 1, when the gate checks the package, then it fails', () => {
    const result = packageStep(['Cargo.toml'], 1);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /cargo package --list failed with exit status 1/);
  });
  function checkReleaseWorkflow(workflow) {
    assert.match(workflow, /^name: release$/m);
    assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\npermissions:\n {2}contents: read\n/m);
    assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
    assert.equal((workflow.match(/secrets\./g) ?? []).length, 0, 'no stored secret: trusted publishing');
    assert.equal((workflow.match(/id-token: write/g) ?? []).length, 1, 'id-token only in the publish job');
    const [head, check, publish] = workflow.split(/\n {2}(?:check|publish-crate):\n/);
    assert.ok(head && check && publish, 'jobs check and publish-crate');
    assert.doesNotMatch(check, /tools\/gate\.sh/, 'the check job does not run the full gate');
    assert.match(check, /run: cargo test --workspace --locked --release/);
    assert.match(publish, /^ {4}needs: check$/m);
    assert.match(publish, /^ {4}environment: crates-io$/m);
    assert.match(publish, /^ {4}permissions:\n {6}contents: read\n {6}id-token: write$/m);
    assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
    assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}[\s\S]*found=true[\s\S]*found=false/);
    assert.match(workflow, /LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-beams/);
    const steps = publish.split(/\n(?= {6}- )/).slice(1);
    const publishSteps = steps.filter((step) => /^ {6}- run: cargo publish --locked$/m.test(step));
    assert.equal(publishSteps.length, 1, 'one cargo publish step');
    assert.match(publishSteps[0], /^ {6}- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
    assert.ok(workflow.startsWith('# Publishes to crates.io when a v* tag is pushed. It uses trusted publishing: the job gets a\n# short-lived token from crates.io through OpenID Connect, so no stored token is needed.\n'));
    const uses = workflow.split('\n').filter((line) => /^\s*(?:-\s*)?uses\s*:/.test(line));
    assert.ok(uses.length >= 4);
    for (const line of uses) assert.match(line, /@[0-9a-f]{40} # \S+$/);
  }
  test('given the release workflow, when checked, then it publishes from a v tag with the organization token only in the publish step', () => {
    checkReleaseWorkflow(readFileSync(join(here, 'release.yml'), 'utf8'));
    checkWorkflows(here);
  });
  test('given a release workflow with a stored token or a gate in the check job, when checked, then it fails', () => {
    const workflow = readFileSync(join(here, 'release.yml'), 'utf8');
    const storedToken = workflow.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}', 'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}');
    const jobToken = workflow.replace('    environment: crates-io\n',
      '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
    const gateInCheck = workflow.replace('      - run: cargo fetch --locked\n', '      - run: nice -n 10 tools/gate.sh\n      - run: cargo fetch --locked\n');
    for (const bad of [storedToken, jobToken, gateInCheck]) {
      assert.notEqual(bad, workflow, 'mutation changes the workflow');
      assert.throws(() => checkReleaseWorkflow(bad), assert.AssertionError);
    }
  });
}
