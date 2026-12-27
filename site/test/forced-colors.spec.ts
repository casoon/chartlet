import { expect, test } from '@playwright/test';

// The contrast themes of Windows, as Chromium emulates them: the browser forces the colors of the
// page and leaves those of an SVG alone, so the charts have to take the system's colors themselves.
for (const colorScheme of ['light', 'dark'] as const) {
  test(`charts take the system colors in forced colors (${colorScheme})`, async ({ page }) => {
    await page.emulateMedia({ forcedColors: 'active', colorScheme });
    await page.goto('showcase/');

    const labels = await page.locator('svg.chartlet-root').evaluateAll((charts) =>
      charts.flatMap((chart) => {
        const label = chart.querySelector('text.chartlet-label, text.chartlet-flow-label');
        // Nodes on the scale of their values keep its colors and bring their own text colors.
        if (!label || chart.querySelector('[class*="chartlet-heat-"]')) return [];
        const probe = document.createElement('span');
        probe.style.color = 'CanvasText';
        chart.parentElement?.append(probe);
        const system = getComputedStyle(probe).color;
        probe.remove();
        return [{ chart: chart.id, fill: getComputedStyle(label).fill, system }];
      }),
    );
    expect(labels.length).toBeGreaterThan(0);
    expect(labels.filter(({ fill, system }) => fill !== system)).toEqual([]);
  });
}
