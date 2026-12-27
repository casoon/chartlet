import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";
import { dirname, join, resolve } from "node:path";
import test from "node:test";

import { renderChart } from "../src/render.mjs";

const packageDirectory = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repository = resolve(packageDirectory, "../..");
const metadata = JSON.parse(
  execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1"], {
    cwd: repository,
    encoding: "utf8",
  }),
);
execFileSync("cargo", ["build", "--quiet"], { cwd: repository });
const binary = join(metadata.target_directory, "debug", "chartlet");
const spec = JSON.parse(
  readFileSync(join(repository, "examples/monthly-trend.json"), "utf8"),
);

test("renders through the CLI without client-side runtime output", () => {
  const result = renderChart(spec, {
    binary,
    format: "html",
    idPrefix: "astro-example",
  });

  assert.match(result.content, /^<figure/);
  assert.match(result.content, /astro-example-title/);
  assert.match(result.content, /class="chartlet-line"/);
  assert.doesNotMatch(result.content, /<script/);
  assert.deepEqual(result.warnings, []);
});

const dailyOrders = JSON.parse(
  readFileSync(join(repository, "examples/daily-orders.json"), "utf8"),
);
const darkRevenue = JSON.parse(
  readFileSync(join(repository, "examples/revenue-vs-forecast.json"), "utf8"),
);

test("carries a time series through the wrapper with its time axis", () => {
  const result = renderChart(dailyOrders, {
    binary,
    format: "html",
    idPrefix: "time-example",
  });

  assert.match(result.content, /<polyline/);
  assert.match(result.content, /<th scope="col">Time<\/th>/);
  assert.match(result.content, /class="chartlet-tick">2026-02-14</);
  assert.deepEqual(result.warnings, []);
});

test("keeps the theme and the declared colors of a dark series", () => {
  const result = renderChart(darkRevenue, { binary, format: "svg" });

  assert.match(result.content, /chartlet-theme-dark/);
  assert.match(result.content, /stroke:var\(--chart-forecast,currentColor\)/);
  assert.deepEqual(result.warnings, []);
});

test("reports a series that outnumbers the plot pixels as a warning", () => {
  const points = Array.from({ length: 1000 }, (_, index) => ({
    time: 1770000000 + index * 3600,
    value: (index % 5) + 1,
  }));
  const result = renderChart(
    {
      schemaVersion: 1,
      type: "time",
      title: "Hourly load",
      timeAxis: { timezone: "UTC" },
      panes: [
        {
          valueAxis: { title: "Load" },
          layers: [{ mark: "line", name: "Load", points }],
        },
      ],
    },
    { binary, format: "svg" },
  );

  assert.equal(result.warnings.length, 1);
  assert.match(result.warnings[0], /warning\[dense_chart\]/);
  assert.match(result.warnings[0], /exceed the 704 horizontal pixels/);
});

const mobileRevenue = JSON.parse(
  readFileSync(join(repository, "examples/mobile-revenue.json"), "utf8"),
);

test("renders the mobile variant alone as SVG", () => {
  const desktop = renderChart(mobileRevenue, { binary, format: "svg", idPrefix: "revenue" });
  const mobile = renderChart(mobileRevenue, {
    binary,
    format: "svg",
    idPrefix: "revenue",
    variant: "mobile",
  });

  assert.match(desktop.content, /^<svg[^>]* width="800"[^>]* id="revenue"/);
  assert.match(mobile.content, /^<svg[^>]* width="360"[^>]* id="revenue-m"/);
  assert.throws(
    () => renderChart(spec, { binary, format: "svg", variant: "mobile" }),
    /missing_mobile at \/mobile/,
  );
});

test("renders the print variant as SVG", () => {
  const print = renderChart(mobileRevenue, {
    binary,
    format: "svg",
    idPrefix: "revenue",
    variant: "print",
  });

  assert.match(print.content, /^<svg[^>]* width="800"[^>]* id="revenue-p"/);
  assert.doesNotMatch(print.content, /var\(/);
  assert.throws(
    () => renderChart(mobileRevenue, { binary, format: "html", variant: "print" }),
    /option_not_supported at \/render\/variant/,
  );
});

test("carries both variants in the HTML profile", () => {
  const result = renderChart(mobileRevenue, { binary, idPrefix: "revenue" });

  assert.match(result.content, /^<div class="chartlet-wrapper chartlet-responsive chartlet-bp-640">/);
  assert.match(result.content, /@container \(max-width:639px\)/);
  assert.match(result.content, /id="revenue"/);
  assert.match(result.content, /id="revenue-m"/);
  assert.equal(result.content.match(/<table>/g).length, 1);
});

test("a project theme in the working directory is the CLI's own and changes no render of either kind", () => {
  const directory = mkdtempSync(join(tmpdir(), "chartlet-theme-"));
  const before = process.cwd();
  try {
    writeFileSync(join(directory, "chartlet.theme.json"), '{"theme":"dark"}');
    process.chdir(directory);
    for (const options of [{}, { theme: "light" }, { theme: { tokens: { accent: "#ff5a5f" } } }]) {
      const asked = { ...options, format: "svg", manifest: true };
      const wasm = renderChart(spec, asked);
      const cli = renderChart(spec, { ...asked, binary });
      assert.equal(cli.content, wasm.content);
      assert.deepEqual(cli.manifest, wasm.manifest);
      assert.doesNotMatch(cli.content, /chartlet-theme-dark/);
    }
  } finally {
    process.chdir(before);
    rmSync(directory, { recursive: true, force: true });
  }
});

for (const [renderer, chartletBin] of [
  ["WebAssembly", undefined],
  ["the CLI", binary],
]) {
  test(`applies a bundled theme and a theme object through ${renderer}`, () => {
    const dark = renderChart(spec, { binary: chartletBin, format: "svg", theme: "dark" });
    assert.match(dark.content, /chartlet-theme-dark/);

    const brand = { theme: "dark", tokens: { accent: "#ff5a5f", background: "#101010" } };
    const themed = renderChart(spec, { binary: chartletBin, format: "svg", theme: brand });
    assert.match(themed.content, /\{--chartlet-accent:#ff5a5f;--chartlet-background:#101010\}/);

    const own = { ...spec, tokens: { accent: "#00ff00" } };
    const kept = renderChart(own, { binary: chartletBin, format: "svg", theme: brand });
    assert.match(kept.content, /--chartlet-accent:#00ff00/);
    assert.doesNotMatch(kept.content, /--chartlet-accent:#ff5a5f/);

    assert.throws(
      () => renderChart(spec, { binary: chartletBin, theme: { tokens: { nope: "#fff" } } }),
      /invalid_token/,
    );
  });
}
