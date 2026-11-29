import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { execute } from './lib/process.mjs';
import { summarize } from './lib/stats.mjs';
import { isolatedEnvironment } from './lib/install-fixture.mjs';

const [before, after, output, sizeArg = '500', samplesArg = '15'] = process.argv.slice(2);
assert.ok(before && after && output, 'Usage: node benchmarks/isolated.mjs BEFORE AFTER REPORT.json [PACKAGES] [SAMPLES]');
const count = Number(sizeArg), samples = Number(samplesArg);
assert.ok(Number.isSafeInteger(count) && count >= 32 && count <= 10_000);
assert.ok(Number.isSafeInteger(samples) && samples >= 5 && samples <= 1000);
const root = await mkdtemp(join(tmpdir(), 'tnpm-isolated-bench-'));
const fixtures = {};
try {
  const rootManifest = { name: 'isolated-bench', version: '1.0.0', dependencies: { 'p0': '1' } };
  const packages = { '': rootManifest };
  const cache = join(root, 'store');
  for (let i = 0; i < count; i++) {
    const data = { name: 'p' + i, version: '1.0.0', dependencies: {
      ['p' + ((i + 1) % count)]: '1',
      ['p' + ((i + 17) % count)]: '1',
    }};
    const text = JSON.stringify(data);
    const integrity = 'sha512-' + createHash('sha512').update(text).digest('base64');
    const dir = join(cache, 'packages-v2', data.name + '@' + data.version);
    await mkdir(join(dir, 'package'), { recursive: true });
    await writeFile(join(dir, 'package/package.json'), text);
    await writeFile(join(dir, '.complete'), integrity);
    packages['node_modules/' + data.name] = [data.version, 'http://127.0.0.1:9/' + data.name, integrity,
      { name: data.name, dependencies: data.dependencies }];
  }
  const input = JSON.stringify({ tnpmLockfileVersion: 1, packages });
  const home = join(root, 'home');
  await mkdir(home);
  const env = { ...isolatedEnvironment(home), TNPM_PROFILE: '1' };
  const args = ['install', '--offline', '--ignore-scripts', '--json', '--node-linker=isolated', '--store-dir', cache];
  for (const [tool, bin] of Object.entries({ before, after })) {
    const cwd = join(root, tool);
    await mkdir(cwd);
    await writeFile(join(cwd, 'package.json'), JSON.stringify(rootManifest));
    fixtures[tool] = { bin: resolve(bin), cwd };
  }
  const times = { before: [], after: [] };
  let expected;
  for (let round = -2; round < samples; round++) {
    for (const tool of round % 2 === 0 ? ['before', 'after'] : ['after', 'before']) {
      const { cwd, bin } = fixtures[tool];
      await rm(join(cwd, 'node_modules'), { recursive: true, force: true });
      await writeFile(join(cwd, 'tnpm-lock.json'), input);
      const start = process.hrtime.bigint();
      const out = await execute(bin, args, { cwd, env, timeout: 120_000 });
      const elapsed = Number(process.hrtime.bigint() - start);
      if (round >= 0) times[tool].push(elapsed);
      assert.equal(JSON.parse(out.stdout).installed, count);
      assert.equal(await readFile(join(cwd, 'node_modules/.tnpm-layout'), 'utf8'), 'isolated\n');
      const hidden = JSON.parse(await readFile(join(cwd, 'node_modules/.tnpm-lock.json'), 'utf8'));
      expected ??= hidden;
      assert.deepEqual(hidden, expected);
      const path = join(cwd, 'node_modules/p0/node_modules/p1/package.json');
      assert.equal(JSON.parse(await readFile(path, 'utf8')).name, 'p1');
    }
  }
  const tools = Object.fromEntries(Object.entries(times).map(([tool, time]) => [tool, summarize(time)]));
  console.log(count, ...Object.values(tools).map(t => (t.p50 / 1e6).toFixed(3)));
  await writeFile(output, JSON.stringify({ count, samples, warmup: 2, unit: 'ns', tools }, null, 2));
} finally {
  await rm(root, { recursive: true, force: true });
}
