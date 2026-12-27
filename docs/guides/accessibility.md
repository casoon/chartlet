---
title: Accessibility
description: How a chart is exposed to assistive technology, and what has been verified so far.
order: 4
---

- The SVG is exposed as a single image (`role="img"`). Its accessible name is the title, and its
  description is generated from the data, for example: “Bar chart with 4 categories and 2 series
  (Budget, Actual). Highest: 160 (Budget in April). Lowest: 120 (Budget in January). 1 value is
  missing.”
- The HTML output adds a `<figure>` with caption and a real `<table>` containing every value,
  including values whose visual label had to be left out. The caption is the visible title: the
  SVG inside the figure draws none, so the title is shown and announced once, while the SVG keeps it
  as its accessible name.
- Series colours stay distinguishable for the common forms of colour-vision deficiency and have at
  least 4.5:1 contrast against white — and against the dark theme's background, where the lowest
  series colour reaches 7.65:1. The legend lists series in the same order as the bars.
- In forced colors, such as the contrast themes of Windows, a chart in the page draws text and
  outlines in the system's text color on its background color and mixes the series colors with the
  text color, so that they stay apart. This goes before themes, tokens and the page's own CSS. The
  scales of heatmaps, calendars and warming stripes keep their colors. A chart in an `<img>` may
  keep its normal colors, depending on the browser; put it into the page where this matters.
- The figure follows the display-mode convention for visualisations: it carries
  `data-viz="chart"`, and its data table is the text layer, marked `data-viz-text`. A page that
  switches visuals off can hide the graphic and keep the table. A host that wraps the SVG profile
  in its own figure gets the description and the table as data with `alternative: true` (see
  [JavaScript runtimes](../javascript/)).
- Diagrams are described by their structure: the description names every participant, step,
  state or component in reading order and says where each one leads, and the data table has a
  row per message, step, transition or component. Every kind of element has its own shape, so
  that its role never rests on its color, and the role colors keep at least 3:1 against the
  background in both themes.
- The focus of a diagram is a group of radio buttons in a disclosure above the figure, operated
  with the usual keyboard; the labels laid over the nodes only give a pointer a larger place to
  choose them. The SVG stays a single image. A figure rendered without the control
  (`focus: false`, or `styles: "external"`) loses nothing but that view: the description and the
  data table name every node and where it leads.
- Text is never removed silently: shortened labels and omitted value labels produce warnings, and
  the full text stays in the specification and the data table.

## What is verified

Every page of this site, including all showcase charts, is checked with axe (WCAG 2.2 AA) in CI.
Testing with VoiceOver and NVDA is still pending; the [task matrix](../../reference/screen-reader-tasks/)
is the plan for it. Until then, treat the output as designed for accessibility, not as verified. The
[support matrix](../../reference/support/) lists the details.

The default palette is designed for light backgrounds; `"theme": "dark"` switches to a dark
palette that paints its own background. This site places light charts on a light surface in its
dark theme for that reason.
