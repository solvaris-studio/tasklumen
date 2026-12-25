import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { MAX_REPORT, MODULES, parse } from '../src/report.ts';

const examples = JSON.parse(readFileSync(new URL('reports.json', import.meta.url), 'utf8'));

test('the app and the server know the same files', () => {
  assert.deepEqual(MODULES, examples.modules);
});

test('what the app sends is read', () => {
  assert.ok(examples.accepted.length > 0);
  for (const text of examples.accepted) {
    const sent = JSON.parse(text);
    const place = sent.file
      ? `${sent.file}:${sent.line}`
      : sent.module + (sent.offset === undefined ? '' : `+${sent.offset}`);
    const { version, arch, windows } = sent;
    assert.deepEqual(parse(text), { version, arch, windows, place }, text);
    assert.ok(text.length <= MAX_REPORT);
  }
});

test('everything else is refused', () => {
  assert.ok(examples.refused.length > 0);
  for (const text of examples.refused) assert.equal(parse(text), null, text);
});

test('one changed character never brings a name into a report', () => {
  // Whatever stands at one place of a good report: it is refused, or every field is still good.
  const field = /^[A-Za-z0-9_.+/:-]+$/;
  for (const text of examples.accepted) {
    for (let at = 0; at < text.length; at += 1) {
      for (const other of ['', ' ', '"', '\\', '\n', '\0', '@', 'é', '..', '/', '%', '<']) {
        const report = parse(text.slice(0, at) + other + text.slice(at + 1));
        if (report) for (const value of Object.values(report)) assert.match(value, field);
      }
    }
  }
});
