export type ChartFormat = "svg" | "html";
export type TableMode = "details" | "visible";
/**
 * Which layout the SVG profile renders; `mobile` needs a `mobile` field in the spec, `print`
 * draws the chart with literal colors for print and PDF renderers, `social` draws it on a
 * 1200 × 630 canvas for link previews such as Open Graph images.
 */
export type ChartVariant = "desktop" | "mobile" | "print" | "social";

/**
 * A theme file: the palette a chart starts from and the colors that replace parts of it. The
 * `tokens` are the names of the `--chartlet-*` custom properties without the prefix, such as
 * `accent`, `text` or `color-1`, with hex values.
 */
export interface ChartTheme {
  theme?: "light" | "dark" | "blueprint";
  tokens?: Record<string, string>;
}

export interface RenderChartOptions {
  format?: ChartFormat;
  table?: TableMode;
  idPrefix?: string;
  variant?: ChartVariant;
  /**
   * The `key` of the view of an architecture model to render; without it, the model's default
   * view. Every variant renders the same view.
   */
  view?: string;
  /**
   * The `key` of the perspective of an architecture diagram to show, in place of the one the
   * model or the rendered view selects. Every variant shows the same perspective.
   */
  perspective?: string;
  /**
   * A theme applied to the specification: `"light"`, `"dark"` or `"blueprint"` for a bundled
   * one, or a theme file as an object. The specification's own `theme` and `tokens` win over it.
   */
  theme?: "light" | "dark" | "blueprint" | "classic" | "editorial" | ChartTheme;
  /**
   * Render every view of an architecture model on one HTML page instead of one view: a
   * navigation of links to the views, the default view first, and each view as a section with
   * its own figure and data table. HTML and the desktop variant only; not together with `view`.
   */
  allViews?: boolean;
  /** Fail on any warning, except those whose code is listed in `allowWarnings`. */
  strict?: boolean;
  /** Warning codes that `strict` lets through, such as `"dense_chart"`. They are still reported. */
  allowWarnings?: string[];
  /** Also return a provenance manifest of the render in `manifest`. */
  manifest?: boolean;
  /**
   * `inline` (default): every chart carries its whole stylesheet. `external`: the page loads
   * `@casoon/chartlet/chartlet.css` once, and a chart carries only its own declared colors. The
   * HTML figure of a chart then has no `<style>` outside its SVGs; a `mobile.breakpoint` other
   * than 640 needs its rule from `stylesheet({ breakpoints })`.
   */
  styles?: "inline" | "external";
  /**
   * Whether the HTML figure of a diagram carries its focus control: radio buttons above the
   * figure, labels over the nodes and a `<style>` with the rules of both. Default: `true` with
   * inline styles, `false` with `styles: "external"`, so that the figure then carries no
   * `<style>` outside its SVGs.
   */
  focus?: boolean;
  /**
   * Also return the chart's text alternative in `alternative`; with `allViews`, that of the
   * default view, and that of every view on the page in `alternatives`.
   */
  alternative?: boolean;
  /**
   * Add the `data-*` hooks that `@casoon/chartlet/interactive` reads: plot geometry, layer
   * groups, the spec ID of each diagram node, connection, frame and lane (`data-chartlet-node`,
   * `data-chartlet-edge`, `data-chartlet-frame`, `data-chartlet-lane`) and unformatted values on
   * the data table (or in a JSON data block in the SVG profile). Off by default; without it the
   * output is unchanged.
   */
  hooks?: boolean;
  /**
   * With `renderChartDetailed` and the bundled WebAssembly build: add `help` to the response,
   * the structured help for layout warnings, also when `strict` rejects them. Off by default, and then the response is
   * unchanged. The compiler renders the specification again to check every correction it offers.
   */
  advice?: boolean;
  /** A `chartlet` executable to render with instead of the bundled WebAssembly build. */
  binary?: string;
}

export interface ChartManifestWarning {
  code: string;
  path: string;
  message: string;
}

/**
 * The provenance of one render. It carries no timestamp: the same render always yields the same
 * manifest.
 */
export interface ChartManifest {
  /** The version of the chartlet crate that rendered. */
  chartlet: string;
  schemaVersion: number;
  /** `sha256:` and the hex SHA-256 of the canonical (parsed and re-serialized) specification. */
  specHash: string;
  /** `sha256:` and the hex SHA-256 of `content` as UTF-8. */
  outputHash: string;
  format: ChartFormat;
  variant: ChartVariant;
  /** The ID prefix passed in, or the one derived from the specification. */
  idPrefix: string;
  /** The key of the view of an architecture model that was rendered; absent without views. */
  view?: string;
  /** The keys of the views shown on one page with `allViews`, in page order; absent otherwise. */
  views?: string[];
  /** The key of the perspective an architecture diagram showed; absent without one. */
  perspective?: string;
  /** The bundled theme named in `options.theme`; absent without one and for a theme object. */
  theme?: string;
  warnings: ChartManifestWarning[];
}

export interface RenderChartResult {
  content: string;
  /**
   * The CSP source expressions (`'sha256-…'`) of every distinct inline `<style>` element in
   * `content`, in order of first appearance — what a strict `style-src` has to allow.
   */
  styleHashes: string[];
  warnings: string[];
  /** Present when `options.manifest` is set. */
  manifest?: ChartManifest;
  /** Present when `options.alternative` is set. */
  alternative?: ChartTextAlternative;
  /**
   * Present when `options.alternative` and `options.allViews` are set: the text alternative of
   * every view on the page, in its order (the default view first), each with its `view` key.
   */
  alternatives?: ChartViewTextAlternative[];
}

/**
 * What a chart says without its graphic: the description its SVG carries and its data table, as
 * text, for a host that builds its own accessible wrapper around the SVG.
 */
export interface ChartTextAlternative {
  description: string;
  table: {
    caption: string;
    /** The column heads; the first names the categories. */
    columns: string[];
    /** One row per category, starting with the category; values as the chart writes them. */
    rows: string[][];
  };
}

/** The text alternative of one view of an architecture model, with the view's key. */
export interface ChartViewTextAlternative extends ChartTextAlternative {
  view: string;
}

export interface StylesheetOptions {
  /**
   * Only the rules of these chart types, such as `["bar", "time"]`; all types when absent. An
   * empty list gives the common part alone.
   */
  types?: string[];
  /**
   * `false` leaves out the common part that every chart relies on, giving only the parts of
   * `types`. Each type's part styles only charts of that type, so parts fetched separately load
   * in any order after the common part.
   */
  common?: boolean;
  /**
   * Container widths in pixels, as `mobile.breakpoint` names them: the rules that switch a
   * chart to its mobile variant below each are appended. The common part carries the rule for
   * the default breakpoint of 640, so only other breakpoints need naming. With `types: []` and
   * `common: false` the result is these rules alone.
   */
  breakpoints?: number[];
}

/** The shared stylesheet that charts rendered with `styles: "external"` rely on. */
export declare function stylesheet(options?: StylesheetOptions): string;

export declare function renderChart(
  spec: Record<string, unknown>,
  options?: RenderChartOptions,
): RenderChartResult;

/** An error or warning as the CLI reports it with `--diagnostics json`. */
export interface ChartDiagnostic {
  code: string;
  /** A JSON Pointer into the specification, or `null` for option errors and `strict_warnings`. */
  path: string | null;
  message: string;
}

/** A change to the specification that a remedy proposes: JSON Patch `add` or `replace`. */
export interface ChartPatchOperation {
  op: "add" | "replace";
  path: string;
  value: unknown;
}

/** A candidate correction of a warning. */
export interface ChartRemedy {
  id: string;
  /** `layout` changes the canvas only; `content` needs a decision of the author and has no patch. */
  kind: "layout" | "content";
  summary: string;
  /** Empty for guidance. Apply it only when the user chooses to; the specification passed in is never changed. */
  patch: ChartPatchOperation[];
  /** The patched specification was rendered to check the remedy. */
  validated: boolean;
  /** That render no longer had the warning and had no new layout warning. */
  resolves: boolean;
}

/** Help for one warning, with `options.advice`. */
export interface ChartHelp {
  code: string;
  /** The path of the warning. */
  path: string;
  /** The field of the specification to look at first. */
  field: string;
  /** The documentation page, relative to the site root. */
  docs: string;
  note?: string;
  remedies: ChartRemedy[];
}

export interface RenderChartDetailedSuccess {
  ok: true;
  content: string;
  styleHashes: string[];
  warnings: ChartDiagnostic[];
  /** Present when `options.manifest` is set. */
  manifest?: ChartManifest;
  /** Present when `options.alternative` is set. */
  alternative?: ChartTextAlternative;
  /**
   * Present when `options.alternative` and `options.allViews` are set: the text alternative of
   * every view on the page, in its order (the default view first), each with its `view` key.
   */
  alternatives?: ChartViewTextAlternative[];
  /** Present when `options.advice` is set and a warning has help. */
  help?: ChartHelp[];
}

export interface RenderChartDetailedFailure {
  ok: false;
  error: ChartDiagnostic;
  warnings: ChartDiagnostic[];
  /** Present when `options.advice` is set and `strict` rejected a warning that has help. */
  help?: ChartHelp[];
}

export type RenderChartDetailedResult = RenderChartDetailedSuccess | RenderChartDetailedFailure;

/**
 * Renders like `renderChart`, but returns a failed render as `{ ok: false, error }` instead of
 * throwing, and every warning as a structured diagnostic. A string `spec` is read as JSON text,
 * so malformed JSON is reported as `invalid_json`. A missing WebAssembly build or CLI still
 * throws.
 */
export declare function renderChartDetailed(
  spec: Record<string, unknown> | string,
  options?: RenderChartOptions,
): RenderChartDetailedResult;

export interface InspectChartOptions {
  /** Inspection codes to leave out, such as `["connection_without_technology"]`. */
  disable?: string[];
  /** A `chartlet` executable to inspect with instead of the bundled WebAssembly build. */
  binary?: string;
}

/** One finding of an inspection, as `chartlet inspect --format json` reports it. */
export interface ChartInspection {
  /** The stable code of the inspection, such as `unlabelled_connection`. */
  code: string;
  /** `gap`: missing documentation the specification has a field for; `hint`: worth a look. */
  severity: "gap" | "hint";
  /** A JSON Pointer to the part of the model the finding is about. */
  path: string;
  message: string;
  /** How to improve it. */
  hint: string;
}

export type InspectChartResult =
  | { ok: true; findings: ChartInspection[] }
  | { ok: false; error: ChartDiagnostic };

/**
 * Runs the inspections of a model without rendering it. An invalid specification, a type
 * without inspections (`inspections_unavailable`) or an unknown code in `disable` is returned as
 * `{ ok: false, error }`. A missing WebAssembly build or CLI still throws.
 */
export declare function inspectChart(
  spec: Record<string, unknown> | string,
  options?: InspectChartOptions,
): InspectChartResult;
