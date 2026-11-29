import assert from 'node:assert/strict';
import { createHash, randomUUID } from 'node:crypto';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';
import { isolatedEnvironment, installedPackages } from './lib/install-fixture.mjs';
import { execute } from './lib/process.mjs';
import { summarize } from './lib/stats.mjs';

const { values } = parseArgs({ options: {
  before: { type: 'string' }, after: { type: 'string', default: 'target/release/tnpm' },
  samples: { type: 'string', default: '21' }, output: { type: 'string' },
} });
const samples = Number(values.samples);
assert.ok(values.before && Number.isSafeInteger(samples) && samples >= 5,
  'Usage: node benchmarks/archive.mjs --before=BINARY [--after=BINARY] [--samples=N] [--output=REPORT.json]');

const archives = await Promise.all([['typescript', '5.9.3'], ['lodash', '4.17.21']].map(async ([name, version]) => {
  const url = `https://registry.npmjs.org/${name}/-/${name}-${version}.tgz`;
  const response = await fetch(url, { signal: AbortSignal.timeout(60_000) });
  assert.ok(response.ok, `Could not fetch ${url}: ${response.status}`);
  const payload = Buffer.from(await response.arrayBuffer());
  return { name, version, payload, integrity: `sha512-${createHash('sha512').update(payload).digest('base64')}` };
}));

const root = await mkdtemp(join(tmpdir(), 'tnpm-archive-'));
const metadataPath = `meta-${randomUUID()}`;
let requests = 0;
const server = createServer((request, response) => {
  const [, kind, name] = request.url.split('/');
  const archive = archives.find(archive => archive.name === name);
  if (!archive || (kind !== metadataPath && kind !== 'tar')) {
    response.writeHead(404).end();
    return;
  }
  requests++;
  const { version, payload, integrity } = archive;
  if (kind === 'tar') {
    response.writeHead(200, { 'Content-Type': 'application/octet-stream', 'Content-Length': payload.length }).end(payload);
  } else {
    const tarball = `http://127.0.0.1:${server.address().port}/tar/${name}`;
    response.writeHead(200, { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' }).end(JSON.stringify({
      name, 'dist-tags': { latest: version }, versions: { [version]: { name, version, dist: { integrity, tarball } } },
    }));
  }
});
try {
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', resolve); });
  const binaries = { before: resolve(values.before), after: resolve(values.after) };
  const fixtures = {};
  for (const [tool, binary] of Object.entries(binaries)) {
    const home = join(root, tool, 'home'), cwd = join(root, tool, 'project');
    await mkdir(home, { recursive: true });
    await mkdir(cwd);
    await writeFile(join(cwd, 'package.json'), JSON.stringify({
      name: 'archive-benchmark', dependencies: Object.fromEntries(archives.map(({ name, version }) => [name, version])),
    }));
    const env = { ...isolatedEnvironment(home), TNPM_PROFILE: '1',
      npm_config_registry: `http://127.0.0.1:${server.address().port}/${metadataPath}/` };
    fixtures[tool] = { home, cwd, binary, env };
  }
  let canonicalLock;
  const expected = archives.map(({ name, version }) => `${name}@${version}`).sort();
  const results = {};
  for (const mode of ['streamed', 'locked', 'warm']) {
    const timings = { before: [], after: [] }, profiles = { before: [], after: [] };
    for (let round = -2; round < samples; round++) {
      for (const tool of round % 2 === 0 ? ['before', 'after'] : ['after', 'before']) {
        const { home, cwd, binary, env } = fixtures[tool];
        const lockPath = join(cwd, 'tnpm-lock.json');
        await rm(join(cwd, 'node_modules'), { recursive: true, force: true });
        if (mode !== 'warm') await rm(join(home, '.tnpm', 'cache'), { recursive: true, force: true });
        if (mode === 'streamed') await rm(lockPath, { force: true });
        else await writeFile(lockPath, canonicalLock);
        const initialRequests = requests;
        const start = process.hrtime.bigint();
        const output = await execute(binary, ['install', '--ignore-scripts', '--json', ...(mode === 'warm' ? ['--offline'] : [])], { cwd, env });
        const elapsed = Number(process.hrtime.bigint() - start);
        assert.equal(requests - initialRequests, archives.length * ({ streamed: 2, locked: 1, warm: 0 }[mode]));
        assert.equal(JSON.parse(output.stdout).installed, archives.length);
        assert.deepEqual(await installedPackages(cwd), expected);
        const lock = await readFile(lockPath);
        canonicalLock ??= lock;
        assert.deepEqual(lock, canonicalLock);
        if (round >= 0) {
          timings[tool].push(elapsed);
          profiles[tool].push(output.stderr.toString().split('\n').filter(line => line.startsWith('tnpm-profile: '))
            .map(line => JSON.parse(line.slice('tnpm-profile: '.length)))
            .filter(({ section }) => ['archive', 'materialize', 'resolve'].includes(section)));
        }
      }
    }
    results[mode] = Object.fromEntries(Object.keys(binaries).map(tool => [tool, { ...summarize(timings[tool]), profiles: profiles[tool] }]));
    const { before, after } = results[mode];
    console.log(`${mode}: ${(before.p50 / 1e6).toFixed(3)} -> ${(after.p50 / 1e6).toFixed(3)} ms p50`);
  }
  if (values.output) {
    const fixture = archives.map(({ name, version, integrity, payload }) => ({ name, version, integrity, bytes: payload.length }));
    await writeFile(resolve(values.output), `${JSON.stringify({ binaries, fixture, samples, unit: 'ns', results }, null, 2)}\n`);
  }
} finally {
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
  await rm(root, { recursive: true, force: true });
}
