import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";

const [root, mode] = process.argv.slice(2);
const read = (file) => fs.readFile(path.join(root, file), "utf8");
const load = async (file) => import(
  "data:text/javascript;base64," + Buffer.from(await read(file)).toString("base64")
);

if (mode === "label") {
  const html = await read("index.html");
  const archivedLabel = /data-fill="wayfinder">([^<]+)/.exec(html)?.[1];
  assert.ok(archivedLabel, "the Wayfinder download label is missing");
  const { onRequest } = await load("functions/_middleware.js");
  globalThis.HTMLRewriter = class {
    on(selector, handler) {
      if (selector === "[data-fill]") this.handler = handler;
      return this;
    }
    async transform(base) {
      let label = await base.text();
      this.handler.element({
        getAttribute: () => "wayfinder",
        setInnerContent: (value) => { label = value; },
      });
      return new Response(label);
    }
  };
  const run = async (labels) => {
    globalThis.fetch = async () => {
      if (labels === null) throw new Error("offline");
      return Response.json(labels);
    };
    return (await onRequest({
      next: async () => new Response(archivedLabel, { headers: { "content-type": "text/html" } }),
      request: new Request("https://fixture.invalid/"),
    })).text();
  };
  for (const missing of [null, {}]) {
    const fallback = await run(missing);
    assert.doesNotMatch(fallback, /v\d|\d+\s*MB/, "the unavailable label feed left a stale release on screen");
  }
  const live = "Archive · 4 MB · candidate";
  assert.equal(await run({ wayfinder: live }), live);
  console.log("failed and empty label requests kept a versionless fallback, and a live label replaced it");
} else if (mode === "privacy") {
  const downloads = await load("functions/downloads.js");
  const stats = await load("functions/stats.js");
  const values = {
    "recent": JSON.stringify([{ at: "2026-11-29T08:15:00", file: "unique-file", first: true }]),
    "last": "2026-11-29T08:15:00",
    "day:2026-11-29": "1",
    "day:2026-11-28": "9",
    "product:quiet-product": "1",
    "product:busy-product": "8",
    "total": "10",
  };
  const env = {
    KADAKEN_STATS: {
      get: async (key) => values[key] ?? null,
      list: async ({ prefix }) => ({
        keys: Object.keys(values).filter((key) => key.startsWith(prefix)).map((name) => ({ name })),
      }),
    },
  };
  const response = await (await downloads.onRequestGet({ env })).json();
  assert.ok(!("recent" in response) && !("last" in response), "public response included event-level download data");
  assert.deepEqual(response.days, { "2026-11-28": 9 });
  assert.deepEqual(response.products, { "busy-product": 8 });
  const html = await (await stats.onRequestGet({ env })).text();
  assert.doesNotMatch(html, /unique-file|2026-11-29|The last few/);
  console.log("both public views removed event rows and hid singleton buckets");
} else {
  throw new Error("choose label or privacy");
}
