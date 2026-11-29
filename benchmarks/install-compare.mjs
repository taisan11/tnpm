import assert from 'node:assert/strict';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';
import { isolatedEnvironment, installedPackages } from './lib/install-fixture.mjs';
import { execute } from './lib/process.mjs';
import { summarize } from './lib/stats.mjs';

const { values } = parseArgs({ options: {
  before: { type: 'string' }, after: { type: 'string' }, output: { type: 'string' },
} });
if (!values.before || !values.after) {
  throw new Error('Usage: node benchmarks/install-compare.mjs --before=BINARY --after=BINARY [--output=REPORT.json]');
}
const binaries = [resolve(values.before), resolve(values.after)];
const fixtures = {
  hono: { dependencies: { hono: '4.11.7' } },
  'vite-react': {
    dependencies: { react: '19.2.0', 'react-dom': '19.2.0' },
    devDependencies: { vite: '7.2.2', '@vitejs/plugin-react': '5.1.1', typescript: '5.9.3' },
  },
};
const root = await mkdtemp(join(tmpdir(), 'tnpm-install-compare-'));
try {
  const results = [];
  for (const [name, deps] of Object.entries(fixtures)) {
    const manifest = JSON.stringify({ name, version: '1.0.0', ...deps });
    const projects = await Promise.all(binaries.map(async (bin, i) => {
      const cwd = join(root, name, String(i), 'project');
      const home = join(cwd, '..', 'home');
      await mkdir(cwd, { recursive: true });
      await mkdir(home);
      await writeFile(join(cwd, 'package.json'), manifest);
      return { cwd, home, bin, env: isolatedEnvironment(home) };
    }));
    const run = ({ bin, cwd, env }, offline) => execute(bin, [
      'install', '--ignore-scripts', '--json', ...(offline ? ['--offline'] : []),
    ], { cwd, env, timeout: 120_000 });
    await run(projects[0], false);
    await run(projects[0], true);
    const read = (project, path) => readFile(join(project.cwd, path));
    const lock = await read(projects[0], 'tnpm-lock.json');
    const hidden = await read(projects[0], 'node_modules/.tnpm-lock.json');
    const installed = await installedPackages(projects[0].cwd);
    await writeFile(join(projects[1].cwd, 'tnpm-lock.json'), lock);
    await run(projects[1], false);
    for (const [mode, count] of [['cold', 7], ['warm', 17], ['noop', 17]]) {
      const samples = [[], []];
      for (let round = -2; round < count; round++) {
        for (const index of round % 2 === 0 ? [0, 1] : [1, 0]) {
          const project = projects[index];
          if (mode !== 'noop') await rm(join(project.cwd, 'node_modules'), { recursive: true, force: true });
          if (mode === 'cold') await rm(join(project.home, '.tnpm', 'cache'), { recursive: true, force: true });
          const start = process.hrtime.bigint();
          const output = await run(project, mode !== 'cold');
          const duration = Number(process.hrtime.bigint() - start);
          assert.equal(JSON.parse(output.stdout).installed, mode === 'noop' ? 0 : installed.length);
          assert.deepEqual(await installedPackages(project.cwd), installed);
          assert.deepEqual(await read(project, 'tnpm-lock.json'), lock);
          assert.deepEqual(await read(project, 'node_modules/.tnpm-lock.json'), hidden);
          if (round >= 0) samples[index].push(duration);
        }
      }
      const [before, after] = samples.map(summarize);
      results.push({ name, deps, mode, installed: installed.length, before, after });
      console.log(`${name} (${installed.length} packages), ${mode}: ${(before.p50 / 1e6).toFixed(3)} -> ${(after.p50 / 1e6).toFixed(3)} ms p50`);
    }
  }
  if (values.output) {
    await writeFile(resolve(values.output), `${JSON.stringify({ binaries, unit: 'ns', results }, null, 2)}\n`);
  }
} finally {
  await rm(root, { recursive: true, force: true });
}
