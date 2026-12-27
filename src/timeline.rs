//! Timelines: one row per item over a shared time axis. A phase is a bar from its start to its
//! end, a milestone a diamond on its day, a marker a dashed line across all rows, and an arrow
//! runs from an item to the ones that follow it. The description and the data table list every
//! item with its days, so that the picture is never the only place they are said.

use std::fmt::Write as _;

use crate::{
    DataTable,
    diagram::{self, arrowhead, pixels, rounded, warn_growth},
    error::ChartWarning,
    layout::{
        CONTENT_LEFT, LABEL_SIZE, count, fit_text, push_title, title_extra, warn_if_labels_omitted,
    },
    metrics::TextMetrics,
    scene::{Element, Line, Rect, Scene, Text, TextAnchor},
    spec::{ChartSpec, Span, TimelineSpec},
    text,
    time::{self, Precision, TimeZone},
};

/// Height of the row of one item.
const ROW: f64 = 30.0;
/// Thickness of a phase bar, and half the height of a milestone's diamond.
const BAR: f64 = 14.0;
const DIAMOND: f64 = 8.0;
/// A phase is drawn this wide at least, so that a day-long phase does not vanish.
const MIN_PHASE: f64 = 3.0;
/// Gap between two legend entries, and the room for a legend swatch.
const LEGEND_GAP: f64 = 16.0;
const LEGEND_SWATCH: f64 = 16.0;
/// Target distance between two ticks of the axis: a date needs less room than a date with a time of
/// day, to the minute or to the second.
const DAY_TICKS: f64 = 64.0;
const MINUTE_TICKS: f64 = 120.0;
const SECOND_TICKS: f64 = 140.0;
/// Space a text keeps from the edge of the canvas, and two marker labels from each other.
const TEXT_GAP: f64 = 4.0;
/// How far an arrow leaves its item before it turns.
const TURN: f64 = 8.0;

const GROUP_CLASSES: [&str; crate::spec::MAX_SERIES] = [
    "chartlet-timeline-phase chartlet-timeline-group-1",
    "chartlet-timeline-phase chartlet-timeline-group-2",
    "chartlet-timeline-phase chartlet-timeline-group-3",
    "chartlet-timeline-phase chartlet-timeline-group-4",
];
const MILESTONE_CLASSES: [&str; crate::spec::MAX_SERIES] = [
    "chartlet-timeline-milestone chartlet-timeline-group-1",
    "chartlet-timeline-milestone chartlet-timeline-group-2",
    "chartlet-timeline-milestone chartlet-timeline-group-3",
    "chartlet-timeline-milestone chartlet-timeline-group-4",
];

fn timeline(spec: &ChartSpec) -> &TimelineSpec {
    spec.timeline
        .as_ref()
        .expect("validated timelines carry a timeline block")
}

/// The zone days are written in: UTC, since they are placed as wall-clock time already.
fn zone(spec: &ChartSpec) -> TimeZone {
    TimeZone::utc().with_locale(spec.locale)
}

/// How finely the timeline writes its dates: as days, or with a time of day once any of them
/// carries one.
fn date_precision(timeline: &TimelineSpec) -> Precision {
    let times: Vec<i64> = timeline
        .items
        .iter()
        .flat_map(|item| {
            [
                item.span(timeline.zone()).begin(),
                item.span(timeline.zone()).finish(),
            ]
        })
        .chain(
            timeline
                .markers
                .iter()
                .map(|marker| marker.at.resolve_wall(timeline.zone()).expect("validated")),
        )
        .collect();
    Precision::of(times.into_iter(), TimeZone::utc()).at_least(Precision::Day)
}

fn write_day(spec: &ChartSpec, epoch: i64, precision: Precision) -> String {
    precision.format(epoch, zone(spec))
}

/// An item's days as text: `2026-01-05 – 2026-03-01` for a phase, one day for a milestone.
fn days(spec: &ChartSpec, span: Span, precision: Precision) -> String {
    match span {
        Span::Phase { start, end } => format!(
            "{} – {}",
            write_day(spec, start, precision),
            write_day(spec, end, precision)
        ),
        Span::Milestone { at } => write_day(spec, at, precision),
    }
}

/// Where everything of one timeline stands: the plot, the axis and the rows.
struct Frame<'a> {
    spec: &'a ChartSpec,
    timeline: &'a TimelineSpec,
    precision: Precision,
    margin: f64,
    /// The left edge of the plot, and the room left of it for the names of the items.
    left: f64,
    gutter: f64,
    plot_width: f64,
    top: f64,
    /// The days the axis runs from and to, in Unix seconds.
    first: i64,
    last: i64,
    /// Whether the dates stand beside the items.
    dates: bool,
    /// The row of every item.
    rows: Vec<usize>,
}

/// The longest axis, in seconds, whose weekends are shaded: 120 days.
const MAX_WEEKEND_SPAN: i64 = 120 * DAY;
const DAY: i64 = 86_400;

/// Seconds as a number to place things by; a timeline spans far less than 2^52 of them.
#[allow(clippy::cast_precision_loss)]
const fn seconds(value: i64) -> f64 {
    value as f64
}

impl Frame<'_> {
    /// The position of a day across the plot.
    fn x(&self, epoch: i64) -> f64 {
        self.left + self.plot_width * seconds(epoch - self.first) / seconds(self.last - self.first)
    }

    /// The middle of the row of item `index`.
    fn center(&self, index: usize) -> f64 {
        self.top + ROW * (count(self.rows[index]) + 0.5)
    }

    fn plot_height(&self) -> f64 {
        count(self.timeline.items.len()) * ROW
    }

    fn width(&self) -> f64 {
        f64::from(self.spec.width)
    }

    /// The middle of a text `half` as wide to either side, moved inward from `x` as far as it
    /// needs to stay on the canvas.
    fn inside(&self, x: f64, half: f64) -> f64 {
        x.min(self.width() - TEXT_GAP - half).max(TEXT_GAP + half)
    }
}

pub(crate) fn layout(
    spec: &ChartSpec,
    warnings: &mut Vec<ChartWarning>,
    metrics: &impl TextMetrics,
) -> Scene {
    let timeline = timeline(spec);
    let compact = spec.width < crate::layout::NARROW;
    let width = f64::from(spec.width);
    let margin = if compact { 12.0 } else { 24.0 };
    let precision = date_precision(timeline);
    let mut elements = Vec::new();
    push_title(
        &mut elements,
        spec,
        margin,
        width - 2.0 * margin,
        metrics,
        warnings,
    );
    // Room for the title, then the legend of the groups, then the labels of the markers.
    let legend_top = 46.0 + title_extra(spec, width - 2.0 * margin, metrics);
    let legend_bottom = push_legend(&mut elements, warnings, spec, (margin, legend_top), metrics);
    let top = legend_bottom.max(legend_top)
        + if timeline.markers.is_empty() {
            14.0
        } else {
            30.0
        };

    let widest = timeline
        .items
        .iter()
        .map(|item| metrics.width(&item.label, LABEL_SIZE))
        .fold(0.0, f64::max);
    let (low, high) = if compact {
        (80.0, 150.0)
    } else {
        (110.0, 240.0)
    };
    let gutter = (widest + 20.0).clamp(low, high).ceil();
    // The longest date text, which stands beside a bar or diamond when `showValues` asks for it;
    // on a phone the dates stay in the tooltips and the table.
    let dates = spec.show_values && !compact;
    let right = if dates {
        timeline
            .items
            .iter()
            .map(|item| {
                metrics.width(
                    &days(spec, item.span(timeline.zone()), precision),
                    LABEL_SIZE,
                )
            })
            .fold(0.0, f64::max)
            .min(width * 0.35)
            + 24.0
    } else {
        8.0
    } + margin;
    let (first, last) = axis_span(timeline);
    let frame = Frame {
        spec,
        timeline,
        precision,
        margin,
        left: margin + gutter,
        gutter,
        plot_width: (width - margin - gutter - right).max(60.0),
        top,
        first,
        last,
        dates,
        rows: timeline.rows(),
    };
    let height = f64::from(spec.height).max(top + frame.plot_height() + 46.0);
    warn_growth(spec, width, height, warnings);
    frame.push_weekends(&mut elements, warnings);
    frame.push_axis(&mut elements, metrics);
    frame.push_markers(&mut elements, warnings, metrics);
    // Arrows go below the items, so that a bar stays whole where an arrow reaches it.
    frame.push_arrows(&mut elements);
    frame.push_items(&mut elements, warnings, metrics);
    Scene {
        width: spec.width,
        height: pixels(height),
        elements,
    }
}

/// The days the axis runs from and to: the first and last of any item or marker, a day wider on
/// either side for a single day, and a little room at both ends.
fn axis_span(timeline: &TimelineSpec) -> (i64, i64) {
    let (first, last) = timeline
        .items
        .iter()
        .flat_map(|item| {
            [
                item.span(timeline.zone()).begin(),
                item.span(timeline.zone()).finish(),
            ]
        })
        .chain(
            timeline
                .markers
                .iter()
                .map(|marker| marker.at.resolve_wall(timeline.zone()).expect("validated")),
        )
        .fold((i64::MAX, i64::MIN), |(first, last), day| {
            (first.min(day), last.max(day))
        });
    if first == last {
        (first - 86_400, last + 86_400)
    } else {
        let pad = (last - first) / 50;
        (first - pad, last + pad)
    }
}

impl Frame<'_> {
    /// Gridlines and the labels of the axis.
    /// Saturdays and Sundays as pale columns behind everything else; with a longer axis they
    /// would be slivers, so they are left out and a warning says so.
    fn push_weekends(&self, elements: &mut Vec<Element>, warnings: &mut Vec<ChartWarning>) {
        if !self.timeline.weekends {
            return;
        }
        if self.last - self.first > MAX_WEEKEND_SPAN {
            warnings.push(ChartWarning::new(
                "weekends_hidden",
                "/timeline/weekends",
                "the axis spans more than 120 days, so weekends are not shaded",
            ));
            return;
        }
        // Days begin at midnight of the timeline's zone.
        let offset = 0;
        let first_day = (self.first + offset).div_euclid(DAY);
        let last_day = (self.last + offset).div_euclid(DAY);
        for day in first_day..=last_day {
            // 1970-01-01 was a Thursday: 0 is Sunday, 6 Saturday.
            if !matches!((day + 4).rem_euclid(7), 0 | 6) {
                continue;
            }
            let from = self.x((day * DAY - offset).max(self.first));
            let to = self.x(((day + 1) * DAY - offset).min(self.last));
            elements.push(Element::Rect(Rect {
                x: from,
                y: self.top,
                width: (to - from).max(0.0),
                height: self.plot_height(),
                class: "chartlet-timeline-weekend",
                series_index: None,
                style_index: None,
                tooltip: None,
            }));
        }
    }

    fn push_axis(&self, elements: &mut Vec<Element>, metrics: &impl TextMetrics) {
        let spacing = match self.precision {
            Precision::Second => SECOND_TICKS,
            Precision::Minute => MINUTE_TICKS,
            _ => DAY_TICKS,
        };
        let ticks = (self.plot_width / spacing).max(2.0).floor();
        let max_ticks = usize::try_from(whole(ticks)).expect("small");
        let label_y = self.top + self.plot_height() + 22.0;
        // A label that would run into the one before it is left out; its gridline stays.
        let mut last_end = f64::NEG_INFINITY;
        for tick in time::ticks(
            self.first,
            self.last,
            zone(self.spec),
            max_ticks,
            self.precision.finest_step(),
            None,
        ) {
            let x = self.x(tick.epoch);
            elements.push(Element::Line(Line {
                x1: x,
                y1: self.top,
                x2: x,
                y2: self.top + self.plot_height(),
                class: "chartlet-grid",
            }));
            let half = metrics.width(&tick.label, LABEL_SIZE) / 2.0;
            let x = self.inside(x, half);
            if x - half < last_end {
                continue;
            }
            last_end = x + half;
            elements.push(Element::Text(Text {
                x,
                y: label_y,
                class: "chartlet-tick",
                anchor: TextAnchor::Middle,
                content: tick.label,
            }));
        }
    }

    /// The middle of every marker label, given the place and the label width of each marker: over its
    /// line, or, where labels would run into each other, ending or starting at it. Of all
    /// combinations the one with the fewest collisions is taken, and among those the one that moves
    /// the fewest labels. A label that still collides is reported.
    fn marker_labels(&self, markers: &[(f64, f64)], warnings: &mut Vec<ChartWarning>) -> Vec<f64> {
        let place = |mut code: usize| -> (usize, Vec<f64>) {
            let mut moved = 0;
            let middles = markers
                .iter()
                .map(|(x, width)| {
                    let half = width / 2.0;
                    let side = code % 3;
                    code /= 3;
                    moved += usize::from(side > 0);
                    self.inside(
                        match side {
                            0 => *x,
                            1 => x + 2.0 - half,
                            _ => x - 2.0 + half,
                        },
                        half,
                    )
                })
                .collect();
            (moved, middles)
        };
        let collides = |middles: &[f64], index: usize| {
            (0..index).any(|other| {
                (middles[index] - middles[other]).abs()
                    < f64::midpoint(markers[index].1, markers[other].1) + TEXT_GAP
            })
        };
        // Validation allows six markers, so there are at most 729 combinations.
        let combinations = 3_usize.pow(u32::try_from(markers.len()).expect("few markers"));
        let (_, middles) = (0..combinations)
            .map(place)
            .min_by_key(|(moved, middles)| {
                let collisions = (0..markers.len())
                    .filter(|index| collides(middles, *index))
                    .count();
                (collisions, *moved)
            })
            .expect("there is always the combination that moves no label");
        for index in (0..markers.len()).filter(|index| collides(&middles, *index)) {
            warnings.push(ChartWarning::new(
                "label_overlap",
                format!("/timeline/markers/{index}/label"),
                "the label overlaps the label of another marker; shorten it or raise width",
            ));
        }
        middles
    }

    /// Dashed lines across all rows with their labels on top; they lie behind the items.
    fn push_markers(
        &self,
        elements: &mut Vec<Element>,
        warnings: &mut Vec<ChartWarning>,
        metrics: &impl TextMetrics,
    ) {
        let mut labels = Vec::new();
        for (index, marker) in self.timeline.markers.iter().enumerate() {
            let x = self.x(marker
                .at
                .resolve_wall(self.timeline.zone())
                .expect("validated"));
            let label = fit_text(
                &marker.label,
                self.plot_width / 2.0,
                LABEL_SIZE,
                metrics,
                warnings,
                &format!("/timeline/markers/{index}/label"),
            );
            labels.push((x, label));
        }
        let widths: Vec<(f64, f64)> = labels
            .iter()
            .map(|(x, label)| (*x, metrics.width(label, LABEL_SIZE)))
            .collect();
        let middles = self.marker_labels(&widths, warnings);
        for ((x, content), middle) in labels.into_iter().zip(middles) {
            elements.push(Element::Line(Line {
                x1: x,
                y1: self.top - 6.0,
                x2: x,
                y2: self.top + self.plot_height(),
                class: "chartlet-timeline-marker",
            }));
            elements.push(Element::Text(Text {
                x: middle,
                y: self.top - 10.0,
                class: "chartlet-timeline-marker-label",
                anchor: TextAnchor::Middle,
                content,
            }));
        }
    }

    /// Where the arrow from item `before` to item `after` runs across the rows between them: just
    /// after the item it leaves if no bar or diamond of those rows stands there, else the nearest
    /// place before the item it reaches or beside a bar, else, with no free place, just after the
    /// item it leaves.
    fn free_turn(&self, before: usize, after: usize, (out, into): (f64, f64)) -> f64 {
        let first_choice = out + TURN;
        let (low, high) = (out + TURN, into - TURN);
        let (top, bottom) = (
            self.rows[before].min(self.rows[after]),
            self.rows[before].max(self.rows[after]),
        );
        let zone = self.timeline.zone();
        let blocked: Vec<(f64, f64)> = self
            .timeline
            .items
            .iter()
            .enumerate()
            .filter(|(item, _)| (top + 1..bottom).contains(&self.rows[*item]))
            .map(|(_, item)| match item.span(zone) {
                Span::Phase { start, end } => (self.x(start) - 3.0, self.x(end) + 3.0),
                Span::Milestone { at } => (self.x(at) - DIAMOND - 3.0, self.x(at) + DIAMOND + 3.0),
            })
            .collect();
        let free = |x: f64| blocked.iter().all(|(from, to)| x < *from || x > *to);
        if high < low || free(first_choice) {
            return first_choice;
        }
        let mut candidates: Vec<f64> = blocked
            .iter()
            .flat_map(|(from, to)| [*from - 3.0, *to + 3.0])
            .chain(std::iter::once(high))
            .filter(|x| (low..=high).contains(x) && free(*x))
            .collect();
        candidates.sort_by(f64::total_cmp);
        candidates.first().copied().unwrap_or(first_choice)
    }

    /// An arrow from every item to each item that follows it.
    fn push_arrows(&self, elements: &mut Vec<Element>) {
        for (index, item) in self.timeline.items.iter().enumerate() {
            for id in &item.after {
                let before = self.timeline.item(id).expect("validated");
                // An arrow leaves a diamond at its right tip and reaches one at its left tip.
                let out = match self.timeline.items[before].span(self.timeline.zone()) {
                    Span::Milestone { at } => self.x(at) + DIAMOND,
                    Span::Phase { end, .. } => self.x(end),
                };
                let into = match item.span(self.timeline.zone()) {
                    Span::Milestone { at } => self.x(at) - DIAMOND,
                    Span::Phase { start, .. } => self.x(start),
                };
                let turn = self.free_turn(before, index, (out, into));
                push_arrow(
                    elements,
                    (out, self.center(before)),
                    (into, self.center(index)),
                    turn,
                );
            }
        }
    }

    /// The bar or diamond of every item, its dates beside it and its name in the gutter.
    fn push_items(
        &self,
        elements: &mut Vec<Element>,
        warnings: &mut Vec<ChartWarning>,
        metrics: &impl TextMetrics,
    ) {
        let groups = self.timeline.groups();
        let class_of = |index: usize, phase: bool| {
            let group = self.timeline.items[index]
                .group
                .as_deref()
                .and_then(|group| groups.iter().position(|known| *known == group));
            match (group, phase) {
                (Some(group), true) => GROUP_CLASSES[group],
                (Some(group), false) => MILESTONE_CLASSES[group],
                (None, true) => "chartlet-timeline-phase",
                (None, false) => "chartlet-timeline-milestone",
            }
        };
        for (index, item) in self.timeline.items.iter().enumerate() {
            let y = self.center(index);
            let span = item.span(self.timeline.zone());
            let progress = self.timeline.progress(index);
            let done = progress.map(|progress| text::percent_done(self.spec.locale, progress));
            let tooltip = Some(format!(
                "{}: {}{}",
                item.label,
                days(self.spec, span, self.precision),
                done.as_ref()
                    .map_or(String::new(), |done| format!(" ({done})")),
            ));
            let label_end = match span {
                Span::Phase { start, end } => {
                    let (x1, x2) = (self.x(start), self.x(end));
                    elements.push(Element::Rect(Rect {
                        x: x1,
                        y: y - BAR / 2.0,
                        width: (x2 - x1).max(MIN_PHASE),
                        height: BAR,
                        class: class_of(index, true),
                        series_index: None,
                        style_index: None,
                        tooltip,
                    }));
                    if let Some(progress) = progress.filter(|progress| *progress > 0.0) {
                        elements.push(Element::Rect(Rect {
                            x: x1,
                            y: y - BAR / 2.0,
                            width: ((x2 - x1).max(MIN_PHASE) * progress).max(1.0),
                            height: BAR,
                            class: "chartlet-timeline-done",
                            series_index: None,
                            style_index: None,
                            tooltip: None,
                        }));
                    }
                    x2.max(x1 + MIN_PHASE)
                }
                Span::Milestone { at } => {
                    let x = self.x(at);
                    elements.push(Element::Polyline(diagram::polyline(
                        vec![
                            (x - DIAMOND, y),
                            (x, y - DIAMOND),
                            (x + DIAMOND, y),
                            (x, y + DIAMOND),
                        ],
                        class_of(index, false),
                        tooltip,
                    )));
                    x + DIAMOND
                }
            };
            if self.dates {
                self.push_dates(elements, index, label_end, warnings, metrics);
            }
            elements.push(Element::Text(Text {
                x: self.left - 12.0,
                y: y + 4.5,
                class: "chartlet-label",
                anchor: TextAnchor::End,
                content: fit_text(
                    &item.label,
                    self.gutter - 16.0,
                    LABEL_SIZE,
                    metrics,
                    warnings,
                    &format!("/timeline/items/{index}/label"),
                ),
            }));
        }
    }

    /// The days of item `index` beside it: on its right, past the arrows that leave it, and on
    /// its left when they do not fit there. With room on neither side they are left out, and a
    /// warning says so: the tooltip and the table still hold them.
    fn push_dates(
        &self,
        elements: &mut Vec<Element>,
        index: usize,
        label_end: f64,
        warnings: &mut Vec<ChartWarning>,
        metrics: &impl TextMetrics,
    ) {
        let item = &self.timeline.items[index];
        let content = days(self.spec, item.span(self.timeline.zone()), self.precision);
        let reach = metrics.width(&content, LABEL_SIZE);
        let followed = self.timeline.items.iter().any(|other| {
            other
                .after
                .iter()
                .any(|id| Some(id.as_str()) == item.id.as_deref())
        });
        let start = label_end + if followed { TURN + 8.0 } else { 8.0 };
        let end = self.x(item.span(self.timeline.zone()).begin()) - DIAMOND - 4.0;
        let (x, anchor) = if start + reach <= self.width() - self.margin {
            (start, TextAnchor::Start)
        } else if end - reach >= self.left - 8.0 {
            (end, TextAnchor::End)
        } else {
            warn_if_labels_omitted(true, warnings);
            return;
        };
        elements.push(Element::Text(Text {
            x,
            y: self.center(index) + 4.0,
            class: "chartlet-value",
            anchor,
            content,
        }));
    }
}

/// A small whole number from a float that was floored.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
const fn whole(value: f64) -> u64 {
    value as u64
}

/// The arrow from where an item ends to where the next one starts: out to the right, across to
/// the row of the next item and in to its start.
fn push_arrow(elements: &mut Vec<Element>, from: (f64, f64), to: (f64, f64), turn: f64) {
    let points = if to.0 >= from.0 + 2.0 * TURN {
        vec![
            from,
            (turn, from.1),
            (turn, to.1),
            (to.0 - diagram::HEAD, to.1),
        ]
    } else {
        // The next item starts before this one ends: round the long way, between the two rows.
        let middle = f64::midpoint(from.1, to.1);
        vec![
            from,
            (from.0 + TURN, from.1),
            (from.0 + TURN, middle),
            (to.0 - TURN, middle),
            (to.0 - TURN, to.1),
            (to.0 - diagram::HEAD, to.1),
        ]
    };
    elements.push(Element::Polyline(diagram::polyline(
        rounded(&points),
        "chartlet-timeline-link",
        None,
    )));
    elements.push(Element::Polyline(arrowhead(
        (to.0, to.1),
        (1.0, 0.0),
        true,
        "chartlet-timeline-head",
    )));
}

/// The legend of the groups, one row or more under the title; returns where it ends.
fn push_legend(
    elements: &mut Vec<Element>,
    warnings: &mut Vec<ChartWarning>,
    spec: &ChartSpec,
    (left, top): (f64, f64),
    metrics: &impl TextMetrics,
) -> f64 {
    let groups = timeline(spec).groups();
    if groups.is_empty() {
        return top;
    }
    let right = f64::from(spec.width) - CONTENT_LEFT.min(left);
    let (mut x, mut y) = (left, top);
    for (index, group) in groups.iter().enumerate() {
        let reach = LEGEND_SWATCH + metrics.width(group, LABEL_SIZE);
        if x > left && x + reach > right {
            x = left;
            y += 20.0;
        }
        elements.push(Element::Rect(Rect {
            x,
            y,
            width: 10.0,
            height: 10.0,
            class: GROUP_CLASSES[index],
            series_index: None,
            style_index: None,
            tooltip: None,
        }));
        elements.push(Element::Text(Text {
            x: x + LEGEND_SWATCH,
            y: y + 9.0,
            class: "chartlet-legend",
            anchor: TextAnchor::Start,
            content: fit_text(
                group,
                (right - x - LEGEND_SWATCH).max(0.0),
                LABEL_SIZE,
                metrics,
                warnings,
                &format!("/timeline/items/{}/group", first_with(spec, group)),
            ),
        }));
        x += reach + LEGEND_GAP;
    }
    y + 26.0
}

fn first_with(spec: &ChartSpec, group: &str) -> usize {
    timeline(spec)
        .items
        .iter()
        .position(|item| item.group.as_deref() == Some(group))
        .expect("a group comes from an item")
}

/// The timeline in sentences: how many items it has and over which days, then every item in
/// order with its days and what it follows.
pub(crate) fn description(spec: &ChartSpec) -> String {
    let timeline = timeline(spec);
    let precision = date_precision(timeline);
    let phases = timeline
        .items
        .iter()
        .filter(|item| matches!(item.span(timeline.zone()), Span::Phase { .. }))
        .count();
    let (first, last) = timeline
        .items
        .iter()
        .fold((i64::MAX, i64::MIN), |(first, last), item| {
            (
                first.min(item.span(timeline.zone()).begin()),
                last.max(item.span(timeline.zone()).finish()),
            )
        });
    let mut description = text::timeline_opening(
        spec.locale,
        (phases, timeline.items.len() - phases),
        (
            &write_day(spec, first, precision),
            &write_day(spec, last, precision),
        ),
    );
    for (index, item) in timeline.items.iter().enumerate() {
        let follows: Vec<&str> = item
            .after
            .iter()
            .map(|id| {
                timeline.items[timeline.item(id).expect("validated")]
                    .label
                    .as_str()
            })
            .collect();
        description.push(' ');
        description.push_str(&text::timeline_item(
            spec.locale,
            &item.label,
            &days(spec, item.span(timeline.zone()), precision),
            &follows,
        ));
        if let Some(progress) = timeline.progress(index) {
            write!(
                description,
                " {}: {}.",
                item.label,
                text::percent_done(spec.locale, progress)
            )
            .expect("writing to String cannot fail");
        }
    }
    if !timeline.markers.is_empty() {
        let markers: Vec<String> = timeline
            .markers
            .iter()
            .map(|marker| {
                format!(
                    "{} ({})",
                    marker.label,
                    write_day(
                        spec,
                        marker.at.resolve_wall(timeline.zone()).expect("validated"),
                        precision
                    )
                )
            })
            .collect();
        description.push_str(&text::timeline_markers(spec.locale, &markers.join(", ")));
    }
    description
}

/// One row per item in order: its kind, days, group and what it follows.
pub(crate) fn data_table(spec: &ChartSpec) -> DataTable {
    let timeline = timeline(spec);
    let words = spec.locale.words();
    let precision = date_precision(timeline);
    let grouped = !timeline.groups().is_empty();
    let followed = timeline.items.iter().any(|item| !item.after.is_empty());
    let mut columns = vec![
        words.item.to_owned(),
        words.message_kind.to_owned(),
        words.begin.to_owned(),
        words.finish.to_owned(),
    ];
    if grouped {
        columns.push(words.group.to_owned());
    }
    if followed {
        columns.push(words.follows.to_owned());
    }
    let progressed = (0..timeline.items.len()).any(|index| timeline.progress(index).is_some());
    if progressed {
        columns.push(words.progress.to_owned());
    }
    let rows = timeline
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let span = item.span(timeline.zone());
            let (kind, begin, finish) = match span {
                Span::Phase { start, end } => (
                    words.phase,
                    write_day(spec, start, precision),
                    write_day(spec, end, precision),
                ),
                Span::Milestone { at } => (
                    words.milestone,
                    write_day(spec, at, precision),
                    String::new(),
                ),
            };
            let mut row = vec![item.label.clone(), kind.to_owned(), begin, finish];
            if grouped {
                row.push(item.group.clone().unwrap_or_default());
            }
            if followed {
                row.push(
                    item.after
                        .iter()
                        .map(|id| {
                            timeline.items[timeline.item(id).expect("validated")]
                                .label
                                .as_str()
                        })
                        .collect::<Vec<_>>()
                        .join(", "),
                );
            }
            if progressed {
                row.push(timeline.progress(index).map_or(String::new(), |progress| {
                    text::percent_done(spec.locale, progress)
                }));
            }
            row
        })
        .collect();
    DataTable {
        caption: format!("{} {}", words.data_for, spec.title),
        columns,
        rows,
    }
}
