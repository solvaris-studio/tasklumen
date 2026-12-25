// The bundle in the runtime of Cloudflare, on this PC: what the other tests cannot see is whether
// it starts there at all.

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { after, test } from 'node:test';
import { createTestHarness } from 'wrangler';

const folder = new URL('../', import.meta.url);
const { accepted, refused } = JSON.parse(readFileSync(new URL('test/reports.json', folder), 'utf8'));

const server = createTestHarness({ workers: [{ configPath: new URL('wrangler.jsonc', folder) }] });
after(() => server.close());

test('the bundle starts, counts, refuses, deletes and logs nothing', async () => {
  const { url } = await server.listen();
  assert.equal(url.hostname, '127.0.0.1');
  const worker = server.getWorker();
  await worker.applyD1Migrations('DB');
  const { DB } = await worker.getEnv();
  const post = async (body) => {
    const headers = { 'Content-Type': 'application/json', 'CF-Connecting-IP': '192.0.2.1' };
    const response = await server.fetch('/v1/crashes', { method: 'POST', headers, body });
    return response.status;
  };
  const count = () => DB.prepare('SELECT SUM(reports) AS reports FROM crashes').first('reports');

  for (const text of accepted) assert.equal(await post(text), 204, text);
  for (const text of refused.slice(0, 20)) assert.equal(await post(text), 400, text);
  assert.equal(await post('x'.repeat(100_000)), 413);
  assert.equal((await server.fetch('/v1/crashes')).status, 405);
  assert.equal(await count(), accepted.length);

  const later = (days) => new Date(Date.now() + days * 24 * 60 * 60 * 1000);
  await worker.scheduled({ cron: '5 0 * * *', scheduledTime: later(89) });
  assert.equal(await count(), accepted.length);
  await worker.scheduled({ cron: '5 0 * * *', scheduledTime: later(90) });
  assert.equal(await count(), null);
  assert.deepEqual(server.getLogs(), []);
});
