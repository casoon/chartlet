//! Candlesticks: one wick from low to high and one body from open to close per observation. A
//! rising candle (close at or above open) has a hollow body and a falling one a filled body, so
//! the direction never rests on the rise and fall colors alone. Once the candles sit closer than
//! three pixels apart, a body has no room for an outline: it becomes a thin filled bar over a
//! paler wick, in the rise or fall color. Closer than two pixels, only the wicks are drawn.

use std::collections::BTreeSet;

use crate::{
    error::{ChartError, ChartWarning},
    layout::{TimeFrame, format_value, time_plot_pixels, tooltip_name, tooltips_fit},
    scene::{Element, Line, Rect},
    spec::{
        CandleStyle, ChartSpec, LayerContext, LayerRef, LayerSpec, MAX_TIME_POINTS_PER_LAYER, Mark,
        NumberStyle, Stroke, ValueFormat, validate_layer_name, validate_number,
    },
    text::{self, CandleSummary},
    time::{Precision, TimeZone},
};

/// A body is never wider than this, however far apart the candles are.
const MAX_BODY: f64 = 16.0;
/// The body of a candle that stands alone: it is the subject of its chart, not one of a row.
const LONE_BODY: f64 = 32.0;
/// Share of the distance between two candles their bodies take; the rest is the gap.
const BODY_SHARE: f64 = 0.7;
/// Below this many pixels per candle a body has no room for its outline, so hollow and filled
/// cannot be told apart.
const PIXELS_PER_CANDLE: u32 = 3;
/// Below this many pixels per candle a body has no room at all: one pixel for the bar and one
/// for the gap to the next.
const PIXELS_PER_NARROW_CANDLE: u32 = 2;

/// How a layer draws its candles, by the room each has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Density {
    /// Hollow and filled bodies with an outline.
    Bodies,
    /// Thin filled bars over paler wicks.
    Narrow,
    /// Wicks only.
    Wicks,
}

impl Density {
    /// The density of `candles` candles on a plot of `plot_pixels` horizontal pixels.
    fn of(candles: usize, plot_pixels: usize) -> Self {
        let per = |pixels: u32| plot_pixels / usize::try_from(pixels).expect("a small number");
        if candles > per(PIXELS_PER_NARROW_CANDLE) {
            Self::Wicks
        } else if candles > per(PIXELS_PER_CANDLE) {
            Self::Narrow
        } else {
            Self::Bodies
        }
    }
}

/// Whether a layer of the chart holds more candles than have room for an outline, so that it,
/// or a zoom window into it, may draw thin bodies.
pub(crate) fn has_narrow_candles(spec: &ChartSpec) -> bool {
    let plot_pixels =
        usize::try_from(time_plot_pixels(spec)).expect("a usize is at least 32 bits wide");
    spec.layers()
        .any(|layer| Density::of(layer.data.len(), plot_pixels) != Density::Bodies)
}

/// Whether a candlestick layer of the chart draws in the `soft` or `solid` style, which bring
/// their own colors.
pub(crate) fn has_bright_candles(spec: &ChartSpec) -> bool {
    spec.layers().any(|layer| {
        layer.mark == Mark::Ohlc
            && matches!(
                layer.candle_style,
                Some(CandleStyle::Soft | CandleStyle::Solid)
            )
    })
}

/// An `ohlc` layer: no field of another mark, a name by the rules of every data layer, and one to
/// 2000 candles whose low lies at or below open and close, whose high lies at or above them, and
/// whose timestamps increase.
pub(crate) fn validate(
    layer: &LayerSpec,
    path: &str,
    context: &LayerContext,
    names: &mut BTreeSet<String>,
    warnings: &mut Vec<ChartWarning>,
) -> Result<(), ChartError> {
    for (field, present, reason) in [
        (
            "points",
            !layer.points.is_empty(),
            "belongs to a line or area layer; candles go in data",
        ),
        (
            "color",
            layer.color.is_some(),
            "does not apply to candles; they take --chartlet-rise and --chartlet-fall, which a page can override",
        ),
        ("from", layer.from.is_some(), "belongs to a band layer"),
        ("to", layer.to.is_some(), "belongs to a band layer"),
        ("top", layer.top.is_some(), "belongs to a band layer"),
        ("bottom", layer.bottom.is_some(), "belongs to a band layer"),
        (
            "time",
            layer.time.is_some(),
            "belongs to an annotation layer",
        ),
        (
            "value",
            layer.value.is_some(),
            "belongs to an annotation layer",
        ),
        (
            "label",
            layer.label.is_some(),
            "belongs to an annotation layer",
        ),
        (
            "shape",
            layer.shape.is_some(),
            "belongs to an annotation layer",
        ),
        ("modeled", layer.modeled, "belongs to a line layer"),
        (
            "stroke",
            layer.stroke != Stroke::Regular,
            "belongs to a line layer",
        ),
        ("dash", layer.dash.is_some(), "belongs to a line layer"),
        (
            "curve",
            layer.curve != crate::spec::Curve::Linear,
            "belongs to a line or area layer",
        ),
    ] {
        if present {
            return Err(ChartError::new(
                "option_not_supported",
                format!("{path}/{field}"),
                format!("{field} {reason}"),
            ));
        }
    }
    validate_layer_name(layer, path, context.named, names)?;

    if layer.data.len() > MAX_TIME_POINTS_PER_LAYER {
        return Err(ChartError::new(
            "too_many_data_points",
            format!("{path}/data"),
            format!("at most {MAX_TIME_POINTS_PER_LAYER} candles are supported per layer"),
        ));
    }
    validate_candles(layer, path, context.zone)?;
    if layer.data.is_empty() {
        return Err(ChartError::new(
            "empty_series",
            format!("{path}/data"),
            "a candlestick layer needs at least one candle",
        ));
    }
    let drawn = match Density::of(layer.data.len(), context.plot_pixels) {
        Density::Bodies => None,
        Density::Narrow => Some((
            PIXELS_PER_CANDLE,
            "their bodies are drawn as thin filled bars over paler wicks, and rising and falling ones differ by color only",
        )),
        Density::Wicks => Some((
            PIXELS_PER_NARROW_CANDLE,
            "only their wicks from low to high are drawn",
        )),
    };
    if let Some((pixels, drawn)) = drawn {
        warnings.push(ChartWarning::new(
            "dense_chart",
            format!("{path}/data"),
            format!(
                "{} candles leave less than {pixels} pixels each; {drawn}",
                layer.data.len()
            ),
        ));
    }
    Ok(())
}

/// Every candle resolves to a timestamp after the one before it, carries finite numbers, and
/// keeps its low and its high outside the body.
fn validate_candles(layer: &LayerSpec, path: &str, zone: TimeZone) -> Result<(), ChartError> {
    let mut previous: Option<i64> = None;
    for (index, candle) in layer.data.iter().enumerate() {
        let candle_path = format!("{path}/data/{index}");
        let epoch = candle.time.resolve(zone).map_err(|message| {
            ChartError::new("invalid_time", format!("{candle_path}/time"), message)
        })?;
        for (field, value) in [
            ("open", candle.open),
            ("high", candle.high),
            ("low", candle.low),
            ("close", candle.close),
        ] {
            validate_number(value, &format!("{candle_path}/{field}"))?;
        }
        if candle.low > candle.open.min(candle.close) {
            return Err(ChartError::new(
                "invalid_candle",
                format!("{candle_path}/low"),
                "low must not lie above open or close",
            ));
        }
        if candle.high < candle.open.max(candle.close) {
            return Err(ChartError::new(
                "invalid_candle",
                format!("{candle_path}/high"),
                "high must not lie below open or close",
            ));
        }
        if previous.is_some_and(|previous| epoch <= previous) {
            return Err(ChartError::new(
                "unordered_time",
                format!("{candle_path}/time"),
                "timestamps must increase from candle to candle",
            ));
        }
        previous = Some(epoch);
    }
    Ok(())
}

/// The median distance between neighbouring candles at the horizontal positions `xs`; `None` for
/// a single candle, which has no neighbour.
fn median_distance(xs: &[f64]) -> Option<f64> {
    let mut distances: Vec<f64> = xs
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .collect();
    if distances.is_empty() {
        return None;
    }
    crate::sort::by(&mut distances, f64::total_cmp);
    let middle = distances.len() / 2;
    Some(if distances.len().is_multiple_of(2) {
        f64::midpoint(distances[middle - 1], distances[middle])
    } else {
        distances[middle]
    })
}

/// The width of every body: a share of the median distance between neighbouring candles, at
/// least one pixel and at most [`MAX_BODY`]; a single candle takes [`LONE_BODY`]. The columns of a
/// time chart take the same width, so a volume column stands under its candle.
pub(crate) fn body_width(xs: &[f64]) -> f64 {
    median_distance(xs).map_or(LONE_BODY, |median| {
        (median * BODY_SHARE).clamp(1.0, MAX_BODY)
    })
}

/// Half the width of the bodies in `pane`, which a measure beside a candle keeps clear of; zero
/// in a pane without candles.
pub(crate) fn half_body(spec: &ChartSpec, pane: usize, frame: &TimeFrame) -> f64 {
    spec.indexed_layers()
        .filter(|entry| entry.pane == pane && !entry.layer.data.is_empty())
        .map(|entry| {
            let xs: Vec<f64> = entry
                .layer
                .resolved_candles(frame.zone)
                .iter()
                .map(|(epoch, _)| frame.x(*epoch))
                .collect();
            body_width(&xs) / 2.0
        })
        .fold(0.0, f64::max)
}

/// Half the room one candle takes on the time axis of `pane`: half the median distance between
/// neighbouring candles. A zone reaches this far beyond the candles at its edges, so that it
/// covers them in full. The candles are those of the pane, or of the first pane that has some,
/// since all panes share the time axis; `None` in a chart without candles.
pub(crate) fn half_slot(spec: &ChartSpec, pane: usize, frame: &TimeFrame) -> Option<f64> {
    let candles = spec
        .indexed_layers()
        // A zoom window can leave a candlestick layer without candles.
        .filter(|entry| !entry.layer.data.is_empty())
        .min_by_key(|entry| (entry.pane != pane, entry.global))?;
    let xs: Vec<f64> = candles
        .layer
        .resolved_candles(frame.zone)
        .iter()
        .map(|(epoch, _)| frame.x(*epoch))
        .collect();
    // A single candle has no neighbour: its room is the one its body is the usual share of.
    Some(median_distance(&xs).unwrap_or(LONE_BODY / BODY_SHARE) / 2.0)
}

/// Draws the candles of one layer: every wick, and while there is room for them, the bodies —
/// with an outline and a tooltip each, or as thin filled bars over paler wicks.
pub(crate) fn push_candles(
    spec: &ChartSpec,
    entry: LayerRef,
    frame: &TimeFrame,
    elements: &mut Vec<Element>,
) {
    let candles = entry.layer.resolved_candles(frame.zone);
    let precision = spec.layer_precision(entry.layer, frame.zone);
    let xs: Vec<f64> = candles.iter().map(|(epoch, _)| frame.x(*epoch)).collect();
    let plot_pixels =
        usize::try_from(time_plot_pixels(spec)).expect("a usize is at least 32 bits wide");
    let density = Density::of(candles.len(), plot_pixels);
    let narrow = density == Density::Narrow;
    // A narrow body leaves a pixel to the next one and is never wider than two.
    let width = if narrow {
        (median_distance(&xs).unwrap_or(2.0) - 1.0).clamp(1.0, 2.0)
    } else {
        body_width(&xs)
    };
    let with_tooltips = tooltips_fit(&xs);
    let name = tooltip_name(spec, entry);
    let style = entry.layer.candle_style.unwrap_or_default();
    for ((epoch, [open, high, low, close]), x) in candles.iter().zip(xs) {
        let rising = close >= open;
        // On a reversed value axis the larger value lies below the smaller one.
        let upright = |a: f64, b: f64| (a.min(b), a.max(b));
        let (top, bottom) = upright(frame.y(*open), frame.y(*close));
        let (wick_top, wick_bottom) = upright(frame.y(*high), frame.y(*low));
        let wick = wick_class(style, rising, narrow);
        // A soft body is translucent: its wick stops at the body instead of running through it.
        let segments = if style == CandleStyle::Soft && density == Density::Bodies {
            vec![(wick_top, top), (bottom, wick_bottom)]
        } else {
            vec![(wick_top, wick_bottom)]
        };
        for (y1, y2) in segments {
            elements.push(Element::Line(Line {
                x1: x,
                y1,
                x2: x,
                y2,
                class: wick,
            }));
        }
        if density == Density::Wicks {
            continue;
        }
        // Open and close alike still leave a visible line.
        let (y, height) = if bottom - top < 1.0 {
            (f64::midpoint(top, bottom) - 0.5, 1.0)
        } else {
            (top, bottom - top)
        };
        let values = [open, high, low, close].map(|value| format_value(*value, frame.style));
        let values = text::candle_values(spec.locale, &values);
        let time = precision.format(*epoch, frame.zone);
        elements.push(Element::Rect(Rect {
            x: x - width / 2.0,
            y,
            width,
            height,
            class: body_class(style, rising, narrow),
            series_index: None,
            style_index: None,
            tooltip: with_tooltips.then(|| match &name {
                Some(name) => format!("{time} – {name}: {values}"),
                None => format!("{time}: {values}"),
            }),
        }));
    }
}

/// The legend sample of a candlestick layer: a rising candle beside a falling one, in the layer's
/// candle style. `y` is the top of the legend row.
pub(crate) fn push_legend_sample(style: CandleStyle, x: f64, y: f64, elements: &mut Vec<Element>) {
    for (center, top, height, rising) in [(x + 6.0, y, 8.0, true), (x + 18.0, y + 2.0, 7.0, false)]
    {
        let (wick, body) = (
            wick_class(style, rising, false),
            body_class(style, rising, false),
        );
        let segments = if style == CandleStyle::Soft {
            vec![(y - 3.0, top), (top + height, y + 12.0)]
        } else {
            vec![(y - 3.0, y + 12.0)]
        };
        for (y1, y2) in segments {
            elements.push(Element::Line(Line {
                x1: center,
                y1,
                x2: center,
                y2,
                class: wick,
            }));
        }
        elements.push(Element::Rect(Rect {
            x: center - 3.0,
            y: top,
            width: 6.0,
            height,
            class: body,
            series_index: None,
            style_index: None,
            tooltip: None,
        }));
    }
}

/// The classes of a wick: its direction, whether it stands under a thin body, and its style.
fn wick_class(style: CandleStyle, rising: bool, narrow: bool) -> &'static str {
    match (style, rising, narrow) {
        (CandleStyle::Hollow, true, false) => "chartlet-wick chartlet-wick-rise",
        (CandleStyle::Hollow, false, false) => "chartlet-wick chartlet-wick-fall",
        (CandleStyle::Hollow, true, true) => {
            "chartlet-wick chartlet-wick-rise chartlet-wick-narrow"
        }
        (CandleStyle::Hollow, false, true) => {
            "chartlet-wick chartlet-wick-fall chartlet-wick-narrow"
        }
        (CandleStyle::Soft | CandleStyle::Solid, true, false) => {
            "chartlet-wick chartlet-wick-rise chartlet-wick-bright"
        }
        (CandleStyle::Soft | CandleStyle::Solid, false, false) => {
            "chartlet-wick chartlet-wick-fall chartlet-wick-bright"
        }
        (CandleStyle::Soft | CandleStyle::Solid, true, true) => {
            "chartlet-wick chartlet-wick-rise chartlet-wick-narrow chartlet-wick-bright"
        }
        (CandleStyle::Soft | CandleStyle::Solid, false, true) => {
            "chartlet-wick chartlet-wick-fall chartlet-wick-narrow chartlet-wick-bright"
        }
    }
}

/// The classes of a body: its direction, whether it is a thin bar, and its style.
fn body_class(style: CandleStyle, rising: bool, narrow: bool) -> &'static str {
    match (style, rising, narrow) {
        (CandleStyle::Hollow, true, false) => "chartlet-candle chartlet-candle-rise",
        (CandleStyle::Hollow, false, false) => "chartlet-candle chartlet-candle-fall",
        (CandleStyle::Hollow, true, true) => {
            "chartlet-candle chartlet-candle-rise chartlet-candle-narrow"
        }
        (CandleStyle::Hollow, false, true) => {
            "chartlet-candle chartlet-candle-fall chartlet-candle-narrow"
        }
        (CandleStyle::Soft, true, false) => {
            "chartlet-candle chartlet-candle-rise chartlet-candle-soft"
        }
        (CandleStyle::Soft, false, false) => {
            "chartlet-candle chartlet-candle-fall chartlet-candle-soft"
        }
        (CandleStyle::Solid, true, false) => {
            "chartlet-candle chartlet-candle-rise chartlet-candle-solid"
        }
        (CandleStyle::Solid, false, false) => {
            "chartlet-candle chartlet-candle-fall chartlet-candle-solid"
        }
        // A thin bar is filled in every style; only its color follows the style.
        (CandleStyle::Soft | CandleStyle::Solid, true, true) => {
            "chartlet-candle chartlet-candle-rise chartlet-candle-narrow chartlet-candle-bright"
        }
        (CandleStyle::Soft | CandleStyle::Solid, false, true) => {
            "chartlet-candle chartlet-candle-fall chartlet-candle-narrow chartlet-candle-bright"
        }
    }
}

/// A change written with its sign: a plus for a rise, the true minus for a fall.
fn signed(value: f64, style: NumberStyle) -> String {
    let written = format_value(value, style);
    if value > 0.0 {
        format!("+{written}")
    } else {
        written
    }
}

/// The sentence about one candlestick layer: first open, last close, the change between them and
/// the extremes, each with its time.
pub(crate) fn describe(
    spec: &ChartSpec,
    entry: LayerRef,
    zone: TimeZone,
    precision: Precision,
    style: NumberStyle,
) -> String {
    let candles = entry.layer.resolved_candles(zone);
    let (first, last) = (
        candles
            .first()
            .expect("validated candle layers have candles"),
        candles
            .last()
            .expect("validated candle layers have candles"),
    );
    let pick = |index: usize, better: fn(f64, f64) -> bool| {
        candles.iter().fold(first, |best, candle| {
            if better(candle.1[index], best.1[index]) {
                candle
            } else {
                best
            }
        })
    };
    let high = pick(1, |candidate, best| candidate > best);
    let low = pick(2, |candidate, best| candidate < best);
    let (open, close) = (first.1[0], last.1[3]);
    let show = |value: f64| format_value(value, style);
    let at = |epoch: i64| spec.position_text(&precision.format(epoch, zone));
    let percent = (open != 0.0).then(|| {
        signed(
            (close - open) / open.abs(),
            NumberStyle {
                format: ValueFormat::Percent,
                decimals: Some(1),
                locale: spec.locale,
                thousands: false,
            },
        )
    });
    let values = [show(open), show(close), show(high.1[1]), show(low.1[2])];
    let times = [at(first.0), at(last.0), at(high.0), at(low.0)];
    text::candles(
        spec.locale,
        &CandleSummary {
            name: entry.layer.name.as_deref(),
            numeric: zone.is_numeric(),
            open: (&values[0], &times[0]),
            close: (&values[1], &times[1]),
            change: &signed(close - open, style),
            percent: percent.as_deref(),
            high: (&values[2], &times[2]),
            low: (&values[3], &times[3]),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::body_width;

    #[test]
    fn bodies_take_a_share_of_the_median_distance_within_their_bounds() {
        assert!((body_width(&[0.0, 10.0, 20.0, 50.0]) - 7.0).abs() < 1e-9);
        assert!((body_width(&[0.0, 100.0]) - 16.0).abs() < 1e-9);
        assert!((body_width(&[40.0]) - 32.0).abs() < 1e-9);
        assert!((body_width(&[0.0, 1.0, 2.0]) - 1.0).abs() < 1e-9);
    }
}
