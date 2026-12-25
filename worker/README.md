# Server for crash reports

A Cloudflare Worker with a D1 database. Tasklumen sends it a report about a crash if the user agreed,
and it counts how many equal reports arrived on each day. [PRIVACY.md](../PRIVACY.md) says what a report
holds and what the server keeps, and `src/report.ts` checks it.

It is not in use yet: `SERVER` in [`crates/update/src/report.rs`](../crates/update/src/report.rs) is `None`,
and until that changes Tasklumen writes, asks and sends nothing.

- One route: `POST /v1/crashes`, at most 512 bytes, only the exact text that the app writes.
- The answer is 204, or 400 for anything that is not a report, 413 if it is too long, 429 if there are
  more than 10 in a minute in one location of Cloudflare, and 503 if the database does not answer.
- The limit is this low so that one sender cannot fill the database with invented places. At 10 a minute the
  longest rows take about 380 MB in 90 days, and a database in the free plan holds 500 MB (292 bytes a row,
  measured in SQLite with 129,600 rows). Senders in several locations can still fill it. The app keeps a
  report that is turned away and tries again at its next start.
- It never reads the address of the sender. Its logs are off, because they would hold that address.
- Once a day it deletes what is older than 90 days. Cloudflare can restore a D1 database to an earlier
  minute (7 days back in the free plan, 30 in the paid one), and that cannot be turned off.

## Test

Needs Node 24 and pnpm. No account and no login: the runtime and the database run on your PC.

```
cd worker
pnpm install --frozen-lockfile --ignore-scripts
pnpm check
pnpm test
```

`pnpm dev` runs it on `http://127.0.0.1:8787`, with a database in `.wrangler`.

## Deploy

For the owner of the Cloudflare account. All of it in this folder, after the steps under "Test".

1. Log in. The browser opens: `pnpm exec wrangler login`
2. Make the database. `--jurisdiction eu` keeps it in the European Union; leave it out if that does not
   matter. It cannot be changed later: `pnpm exec wrangler d1 create tasklumen-crash-reports --jurisdiction eu`
3. Put the `database_id` that it prints into `wrangler.jsonc`, in place of the zeros. It is not a secret.
4. Make the table: `pnpm exec wrangler d1 migrations apply DB --remote`
5. Publish the server: `pnpm exec wrangler deploy`. It prints the address, such as
   `https://tasklumen-crash-reports.<your name>.workers.dev`.
6. Send a report by hand, in PowerShell. The answer has to be 204:

   ```powershell
   $report = '{"format":1,"version":"0.1.0","arch":"x64","windows":"26100.1","module":"other"}'
   (Invoke-WebRequest '<the address>/v1/crashes' -Method Post -ContentType 'application/json' -Body $report).StatusCode
   ```

7. Look at the reports, and delete the one you sent:

   ```
   pnpm exec wrangler d1 execute DB --remote --command "SELECT version, place, SUM(reports) AS reports FROM crashes GROUP BY version, place ORDER BY reports DESC"
   pnpm exec wrangler d1 execute DB --remote --command "DELETE FROM crashes"
   ```

8. In a pull request, set `SERVER` to `Some("<the address>/v1/crashes")`, and change with it what says that
   nothing is sent:

   - the first paragraph of `PRIVACY.md`, and the same in `site/text/privacy.he.md`, with the new SHA-256 of
     `PRIVACY.md` in its first line
   - the answer to "Does it send anything?" in `site/text/help.en.md` and `site/text/help.he.md`
   - the tests `without_a_server_the_control_does_nothing` in `apps/tasklumen/src/crashes.rs` and
     `a_crash_leaves_nothing_without_a_server` in `apps/tasklumen/tests/crashes.rs`

   From the next release on, Tasklumen asks and sends as the user chose. An address in a published version
   has to stay.

To find the function of a place like `tasklumen.exe+4660`, use the debug symbols of that version.
