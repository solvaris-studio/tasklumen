// Counts the crash reports of Tasklumen (PRIVACY.md, "Crash reports").
//
// It never reads the address of a sender, and it logs nothing: the log of a Worker would hold the
// address (see "observability" in wrangler.jsonc).

import { KEEP_DAYS, MAX_REPORT, parse } from './report.ts';

const PATH = '/v1/crashes';
const DAY = 24 * 60 * 60 * 1000;

export default {
  async fetch(request, env): Promise<Response> {
    if (new URL(request.url).pathname !== PATH) return answer(404);
    if (request.method !== 'POST') return answer(405, { Allow: 'POST' });
    if (request.headers.get('Content-Type') !== 'application/json') return answer(415);
    // One limit for everybody in a location of Cloudflare: one for each sender would need the address.
    // The app keeps a report that is turned away, and tries again at its next start.
    const { success } = await env.LIMIT.limit({ key: 'all' });
    if (!success) return answer(429, { 'Retry-After': '60' });

    const text = await read(request);
    if (text === null) return answer(413);
    const report = parse(text);
    if (!report) return answer(400);
    try {
      await env.DB.prepare(
        `INSERT INTO crashes (day, version, arch, windows, place, reports) VALUES (?, ?, ?, ?, ?, 1)
         ON CONFLICT DO UPDATE SET reports = reports + 1`,
      )
        .bind(dayOf(Date.now()), report.version, report.arch, report.windows, report.place)
        .run();
    } catch {
      return answer(503);
    }
    return answer(204);
  },

  /** Once a day. If one run fails, the next one deletes more. */
  async scheduled(controller, env): Promise<void> {
    await env.DB.prepare('DELETE FROM crashes WHERE day <= ?')
      .bind(dayOf(controller.scheduledTime - KEEP_DAYS * DAY))
      .run();
  },
} satisfies ExportedHandler<Env>;

function answer(status: number, headers?: Record<string, string>): Response {
  return new Response(null, { status, headers });
}

/** The day in UTC, as `2027-01-31`. A report gets no other time. */
function dayOf(time: number): string {
  return new Date(time).toISOString().slice(0, 10);
}

/** The text of the request, or `null` as soon as it is longer than a report can be. */
async function read(request: Request): Promise<string | null> {
  if (Number(request.headers.get('Content-Length')) > MAX_REPORT) return null;
  const bytes = new Uint8Array(MAX_REPORT);
  let length = 0;
  for await (const part of request.body ?? []) {
    if (length + part.length > MAX_REPORT) return null;
    bytes.set(part, length);
    length += part.length;
  }
  // Bytes that are no text become a character that no report has. So does a mark at the start.
  return new TextDecoder('utf-8', { ignoreBOM: true }).decode(bytes.subarray(0, length));
}
