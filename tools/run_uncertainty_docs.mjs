// Run exactly the guide programs and compare their printed output.
// --write refreshes the displayed output after a deliberate example change.
import {spawnSync} from 'node:child_process';
import {readFileSync, writeFileSync, mkdirSync, globSync} from 'node:fs';
import {resolve, dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import assert from 'node:assert/strict';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const out = resolve(root, 'target/uncertainty-guide');
const page = resolve(root, 'docs/guide/numbers-with-an-uncertainty.md');
const release = resolve(root, 'target/release');
const block = /<!-- run: ([\w-]+) -->\n```(\w+)\n([\s\S]*?)\n```\n\n```text\n([\s\S]*?)\n```/g;
const env = {...process.env, LC_ALL: 'C', LD_LIBRARY_PATH: release,
  RICEMATH_BEAMS_LIB: resolve(release, 'libricemath_beams_capi.so')};

function run(args, cwd = root) {
  const result = spawnSync(args[0], args.slice(1), {
    cwd, env, encoding: 'utf8',
    timeout: Math.max(1, Math.min(45000, 59000 - (Date.now() - started))),
    maxBuffer: 4 * 1024 * 1024,
  });
  if (result.error) throw result.error;
  assert.equal(result.status, 0, `${args[0]}: ${result.stdout}\n${result.stderr}`);
  return result.stdout;
}

function execute(name, language, source) {
  const suffix = {rust:'rs', c:'c', go:'go', js:'mjs', python:'py', r:'R',
    perl:'pl', matlab:'m', java:'java', csharp:'cs', ada:'adb', fortran:'f90', cobol:'cob'}[language];
  assert.ok(suffix, `unknown language ${language}`);
  const stem = language === 'java' ? 'GuideExample' : language === 'ada' ? 'guide_example' : name;
  const path = resolve(out, `${stem}.${suffix}`);
  const binary = resolve(out, name);
  writeFileSync(path, source + '\n');
  switch (language) {
    case 'rust': {
      const dependencies = new Set([resolve(release, 'deps')]);
      for (const artifact of globSync(`${release}/build/**/out/*.rlib`)) dependencies.add(dirname(artifact));
      run(['rustc', '--edition=2021', path, '--extern',
        `ricemath_beams=${release}/libricemath_beams.rlib`,
        ...[...dependencies].flatMap(p => ['-L', `dependency=${p}`]), '-o', binary]);
      break;
    }
    case 'c':
      run(['cc', '-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I',
        resolve(root, 'capi/include'), path, `${release}/libricemath_beams_capi.a`,
        '-ldl', '-lpthread', '-lm', '-o', binary]);
      break;
    case 'go': return run(['go', 'run', '-p', '2', path], resolve(root, 'go'));
    case 'js': return run(['node', '--input-type=module', '--eval', source]);
    case 'python':
      env.PYTHONPATH = resolve(root, 'python');
      env.PYTHONDONTWRITEBYTECODE = '1';
      return run(['python3', path]);
    case 'r': return run(['Rscript', path]);
    case 'perl': return run(['perl', '-I', resolve(root, 'perl/lib'), path]);
    case 'matlab': return run(['octave', '--no-gui', '--no-window-system', '--norc', '--quiet',
      '--eval', `addpath('${root}/matlab/src', '${root}/matlab/generated', '${root}/target/matlab'); run('${path}');`]);
    case 'java':
      run(['javac', '-J-XX:ActiveProcessorCount=2', '--release', '22', '-Xlint:all', '-Werror',
        '-cp', resolve(root, 'target/java-main'), '-d', out, path]);
      return run(['java', '-XX:ActiveProcessorCount=2', '--enable-native-access=ALL-UNNAMED',
        `-Dricemath.beams.lib=${env.RICEMATH_BEAMS_LIB}`, '-cp',
        `${root}/target/java-main:${out}`, 'GuideExample']);
    case 'csharp':
      run(['dotnet', 'build', resolve(root, 'csharp/guide/GuideExample.csproj'), '-c', 'Release',
        '--nologo', '-v', 'q', '-warnaserror', `-p:GuideSource=${path}`]);
      return run(['dotnet', resolve(root, 'target/csharp/bin/GuideExample/Release/GuideExample.dll')]);
    case 'ada':
      run(['gnatmake', '-q', '-gnat2022', '-j2', '-D', out, `-I${root}/ada/src`, path,
        '-o', binary, '-largs', '-Wl,--no-as-needed', `-L${release}`, '-lricemath_beams_capi']);
      break;
    case 'fortran':
      run(['gfortran', '-std=f2018', '-Wall', '-Wextra', '-Werror', '-I', `${root}/fortran/src`,
        '-J', out, `${root}/fortran/src/ricemath_beams.f90`, path,
        '-L', release, '-lricemath_beams_capi', '-o', binary], out);
      break;
    case 'cobol':
      run(['cobc', '-x', '-free', '-Wall', '-Wextra', '-Werror', '-I', `${root}/cobol/copy`,
        path, '-L', release, '-lricemath_beams_capi', '-o', binary]);
      break;
  }
  return run([binary]);
}

assert.ok(process.argv.length === 2 || (process.argv.length === 3 && process.argv[2] === '--write'));
let text = readFileSync(page, 'utf8');
const programs = [...text.matchAll(block)];
assert.equal(programs.length, [...text.matchAll(/^```(?!text)\w+/gm)].length, 'unchecked guide fence');
mkdirSync(out, {recursive: true});
const started = Date.now();
for (const program of programs) {
  const [whole, name, language, source, expected] = program;
  const actual = execute(name, language, source).replace(/\n+$/, '');
  if (process.argv[2] === '--write') {
    const outputStart = whole.lastIndexOf('```text\n') + '```text\n'.length;
    text = text.replace(whole, whole.slice(0, outputStart) + actual + '\n```');
    writeFileSync(page, text);
  } else assert.equal(actual, expected, `${name}: guide output differs`);
  console.log(`uncertainty guide: ${name} output agrees`);
}
console.log(`uncertainty guide: ${programs.length} programs passed in ${Date.now() - started} ms`);
