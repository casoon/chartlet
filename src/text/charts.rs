//! The words of charts along an axis or in panels: time, bars, stripes, calendars, candles,
//! ranges, timelines, waterfalls, waffles, parliaments, treemaps and Sankey diagrams.

use super::plural;
use crate::spec::Locale;
use std::fmt::Write as _;

/// Where a value lies, for the extremes of a description: `Budget in Feb` or `Budget, Feb`.
pub(crate) fn series_at(locale: Locale, name: &str, category: &str) -> String {
    match locale {
        Locale::En => format!("{name} in {category}"),
        Locale::De => format!("{name}, {category}"),
    }
}

/// Where a value lies along a numeric axis, for the extremes of a description: `Peaks at Bar 3`
/// or `Peaks, Bar 3`. A position is not a category a value is "in".
pub(crate) fn series_at_position(locale: Locale, name: &str, position: &str) -> String {
    match locale {
        Locale::En => format!("{name} at {position}"),
        Locale::De => format!("{name}, {position}"),
    }
}

/// The span of time a zone covers: both ends, or the one that is given.
pub(crate) fn zone_times(locale: Locale, from: Option<&str>, to: Option<&str>) -> Option<String> {
    match (locale, from, to) {
        // A zone over a single candle starts and ends at the same time.
        (_, Some(from), Some(to)) if from == to => Some(from.to_owned()),
        (Locale::En, Some(from), Some(to)) => Some(format!("{from} to {to}")),
        (Locale::De, Some(from), Some(to)) => Some(format!("{from} bis {to}")),
        (Locale::En, Some(from), None) => Some(format!("from {from}")),
        (Locale::De, Some(from), None) => Some(format!("ab {from}")),
        (Locale::En, None, Some(to)) => Some(format!("until {to}")),
        (Locale::De, None, Some(to)) => Some(format!("bis {to}")),
        (_, None, None) => None,
    }
}

/// The range of values a zone covers: both edges, or the one that is given.
pub(crate) fn zone_values(
    locale: Locale,
    bottom: Option<&str>,
    top: Option<&str>,
) -> Option<String> {
    match (locale, bottom, top) {
        (Locale::En, Some(bottom), Some(top)) => Some(format!("values {bottom} to {top}")),
        (Locale::De, Some(bottom), Some(top)) => Some(format!("Werte {bottom} bis {top}")),
        (Locale::En, Some(bottom), None) => Some(format!("values above {bottom}")),
        (Locale::De, Some(bottom), None) => Some(format!("Werte über {bottom}")),
        (Locale::En, None, Some(top)) => Some(format!("values below {top}")),
        (Locale::De, None, Some(top)) => Some(format!("Werte unter {top}")),
        (_, None, None) => None,
    }
}

/// What a measure spans: both values and the difference between them.
pub(crate) fn measure(locale: Locale, bottom: &str, top: &str, difference: &str) -> String {
    match locale {
        Locale::En => format!("{bottom} to {top}, difference {difference}"),
        Locale::De => format!("{bottom} bis {top}, Differenz {difference}"),
    }
}

/// What the opening sentence of a time chart calls the chart, and what it counts along the axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TimeForm {
    /// Lines and areas over a calendar axis.
    Time,
    /// The same along a numeric axis, which holds no times: a line chart.
    Line,
    /// A chart with a candlestick layer, on either axis. With `counted`, every position carries
    /// a candle, and the positions are counted as candles instead of points.
    Candles { counted: bool },
}

impl TimeForm {
    const fn chart(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::Time, Locale::En) => "Time chart",
            (Self::Time, Locale::De) => "Zeitreihe",
            (Self::Line, Locale::En) => "Line chart",
            (Self::Line, Locale::De) => "Liniendiagramm",
            (Self::Candles { .. }, Locale::En) => "Candlestick chart",
            (Self::Candles { .. }, Locale::De) => "Kerzendiagramm",
        }
    }

    /// The counted noun after "with" or „mit“.
    fn counted(self, locale: Locale, count: usize) -> &'static str {
        match (self, locale) {
            (Self::Candles { counted: true }, Locale::En) => plural(count, "candle", "candles"),
            (Self::Candles { counted: true }, Locale::De) => plural(count, "Kerze", "Kerzen"),
            (_, Locale::En) => plural(count, "point", "points"),
            (_, Locale::De) => plural(count, "Punkt", "Punkten"),
        }
    }
}

/// The opening sentence of a time chart.
pub(crate) fn time_opening(
    locale: Locale,
    form: TimeForm,
    points: usize,
    range: &str,
    names: &[String],
    modeled: bool,
) -> String {
    let chart = form.chart(locale);
    let counted = form.counted(locale, points);
    match (locale, names.len() > 1) {
        (Locale::En, true) => format!(
            "{chart} with {points} {counted} {range} and {} series ({}).",
            names.len(),
            names.join(", ")
        ),
        (Locale::De, true) => format!(
            "{chart} mit {points} {counted} {range} und {} Reihen ({}).",
            names.len(),
            names.join(", ")
        ),
        (Locale::En, false) if modeled => {
            format!("{chart} with {points} {counted} {range}, modelled.")
        }
        (Locale::De, false) if modeled => {
            format!("{chart} mit {points} {counted} {range}, modelliert.")
        }
        (Locale::En, false) => format!("{chart} with {points} {counted} {range}."),
        (Locale::De, false) => format!("{chart} mit {points} {counted} {range}."),
    }
}

/// The opening sentence of small multiples: a time chart in panels, laid out in a grid.
pub(crate) fn multiples_opening(
    locale: Locale,
    form: TimeForm,
    panels: &[String],
    range: &str,
    names: &[String],
    shared: bool,
) -> String {
    let axis = match (locale, shared) {
        (Locale::En, true) => "a shared value axis",
        (Locale::En, false) => "a value axis of their own",
        (Locale::De, true) => "gemeinsamer Werteachse",
        (Locale::De, false) => "je eigener Werteachse",
    };
    let mut text = match locale {
        Locale::En => format!(
            "{} in {} {} ({}) with {axis}, each {range}",
            form.chart(locale),
            panels.len(),
            plural(panels.len(), "panel", "panels"),
            panels.join(", ")
        ),
        Locale::De => format!(
            "{} in {} {} ({}) mit {axis}, jeweils {range}",
            form.chart(locale),
            panels.len(),
            plural(panels.len(), "Feld", "Feldern"),
            panels.join(", ")
        ),
    };
    if names.len() > 1 {
        let showing = match locale {
            Locale::En => "showing",
            Locale::De => "mit",
        };
        text.push_str(", ");
        text.push_str(showing);
        text.push(' ');
        text.push_str(&names.join(", "));
    }
    text.push('.');
    text
}

/// The axis the stacked panes of a time chart share: the time axis, or a numeric axis with its
/// title, if it has one.
#[derive(Debug, Clone, Copy)]
pub(crate) enum SharedAxis<'a> {
    Time,
    Numeric(Option<&'a str>),
}

/// The sentence that names the stacked panes of a time chart.
pub(crate) fn panes(locale: Locale, labels: &[String], axis: SharedAxis) -> String {
    let axis = match (locale, axis) {
        (Locale::En, SharedAxis::Time) => "one time axis".to_owned(),
        (Locale::De, SharedAxis::Time) => "einer Zeitachse".to_owned(),
        (Locale::En, SharedAxis::Numeric(None)) => "one shared axis".to_owned(),
        (Locale::De, SharedAxis::Numeric(None)) => "einer gemeinsamen Achse".to_owned(),
        (Locale::En, SharedAxis::Numeric(Some(title))) => format!("one shared axis ({title})"),
        (Locale::De, SharedAxis::Numeric(Some(title))) => {
            format!("einer gemeinsamen Achse ({title})")
        }
    };
    match locale {
        Locale::En => format!(
            " {} stacked panes on {axis}: {}.",
            labels.len(),
            labels.join(", ")
        ),
        Locale::De => format!(
            " {} übereinanderliegende Teildiagramme auf {axis}: {}.",
            labels.len(),
            labels.join(", ")
        ),
    }
}

/// The four values of a candle, for its tooltip: open, high, low and close, already written.
pub(crate) fn candle_values(locale: Locale, values: &[String; 4]) -> String {
    let words = locale.words();
    // A German number carries a decimal comma, so its values are kept apart by semicolons.
    let separator = match locale {
        Locale::En => ", ",
        Locale::De => "; ",
    };
    [words.open, words.high, words.low, words.close]
        .iter()
        .zip(values)
        .map(|(word, value)| format!("{word} {value}"))
        .collect::<Vec<_>>()
        .join(separator)
}

/// What a candlestick layer says in a description: where it opened and closed, how much it
/// changed, and its highest high and lowest low. Every value comes written, each with its time;
/// `percent` is missing when the first open is zero. On a `numeric` axis the second of each pair
/// is a position, not a date.
pub(crate) struct CandleSummary<'a> {
    pub name: Option<&'a str>,
    pub numeric: bool,
    pub open: (&'a str, &'a str),
    pub close: (&'a str, &'a str),
    pub change: &'a str,
    pub percent: Option<&'a str>,
    pub high: (&'a str, &'a str),
    pub low: (&'a str, &'a str),
}

/// The sentence about one candlestick layer, see [`CandleSummary`].
pub(crate) fn candles(locale: Locale, summary: &CandleSummary) -> String {
    let percent = summary
        .percent
        .map_or_else(String::new, |percent| format!(" ({percent})"));
    let name = summary
        .name
        .map_or_else(String::new, |name| format!("{name}: "));
    let CandleSummary {
        open,
        close,
        high,
        low,
        change,
        ..
    } = summary;
    match (locale, summary.name.is_some()) {
        // A position takes "at" and „bei“, where a date takes "on" and „am“.
        (Locale::En, named) if summary.numeric => format!(
            " {name}{} {} at {}, close {} at {}, a change of {change}{percent}; high {} at {}, low {} at {}.",
            if named { "open" } else { "Open" },
            open.0,
            open.1,
            close.0,
            close.1,
            high.0,
            high.1,
            low.0,
            low.1,
        ),
        (Locale::De, _) if summary.numeric => format!(
            " {name}Eröffnung {} bei {}, Schluss {} bei {}, Veränderung {change}{percent}; Hoch {} bei {}, Tief {} bei {}.",
            open.0, open.1, close.0, close.1, high.0, high.1, low.0, low.1,
        ),
        (Locale::En, named) => format!(
            " {name}{} at {} on {} and closed at {} on {}, a change of {change}{percent}; high {} on {}, low {} on {}.",
            if named { "opened" } else { "Opened" },
            open.0,
            open.1,
            close.0,
            close.1,
            high.0,
            high.1,
            low.0,
            low.1,
        ),
        (Locale::De, _) => format!(
            " {name}Eröffnung {} am {}, Schluss {} am {}, Veränderung {change}{percent}; Hoch {} am {}, Tief {} am {}.",
            open.0, open.1, close.0, close.1, high.0, high.1, low.0, low.1,
        ),
    }
}

/// The sentence about uncertainty bands.
pub(crate) fn bands(locale: Locale, banded: usize, hatched: bool) -> String {
    match locale {
        Locale::En => format!(
            " {} a shaded band from {} lower to {} upper bound{}; the data table lists both.",
            plural(banded, "One line has", "Lines have"),
            plural(banded, "its", "their"),
            plural(banded, "its", "their"),
            if hatched {
                ", hatched where modelled"
            } else {
                ""
            }
        ),
        Locale::De => format!(
            " {} ein schattiertes Band von der unteren bis zur oberen Grenze{}; die Datentabelle nennt beide.",
            plural(banded, "Eine Linie hat", "Linien haben je"),
            if hatched {
                ", schraffiert, wo modelliert"
            } else {
                ""
            }
        ),
    }
}

/// The opening sentence of small multiples of bars: a bar chart in panels, laid out in a grid.
pub(crate) fn panel_bars_opening(locale: Locale, panels: usize, categories: usize) -> String {
    match locale {
        Locale::En => format!(
            "Bar chart in {panels} {} over {categories} {}, each with its own value axis.",
            plural(panels, "panel", "panels"),
            plural(categories, "category", "categories")
        ),
        Locale::De => format!(
            "Balkendiagramm in {panels} {} über {categories} {}, jedes mit eigener Wertachse.",
            plural(panels, "Feld", "Feldern"),
            plural(categories, "Kategorie", "Kategorien")
        ),
    }
}

/// The notes under the panel titles of small multiples, as `title: note` separated by semicolons.
pub(crate) fn panel_notes(locale: Locale, notes: &str) -> String {
    match locale {
        Locale::En => format!(" Notes: {notes}."),
        Locale::De => format!(" Hinweise: {notes}."),
    }
}

/// Stacked areas, named from the bottom up; a stream is centered on a moving baseline, so its
/// thickness shows the value.
pub(crate) fn stacked_areas(locale: Locale, names: &str, stream: bool) -> String {
    match (locale, stream) {
        (Locale::En, false) => {
            format!(" Stacked areas, from the bottom up: {names}; the top edge shows their total.")
        }
        (Locale::De, false) => format!(
            " Gestapelte Flächen, von unten nach oben: {names}; die Oberkante zeigt ihre Summe."
        ),
        (Locale::En, true) => format!(
            " Streamgraph, from the bottom up: {names}; the areas are centered on a moving baseline, so thickness shows the value and position does not; the scale bar marks one step."
        ),
        (Locale::De, true) => format!(
            " Streamgraph, von unten nach oben: {names}; die Flächen sind um eine wandernde Grundlinie zentriert, die Dicke zeigt den Wert, nicht die Lage; der Maßstabsbalken markiert einen Schritt."
        ),
    }
}

/// The sentence about area layers; `names` lists them, empty for a single unnamed one.
pub(crate) fn areas(locale: Locale, names: &[String]) -> String {
    match (locale, names.len()) {
        (Locale::En, 0) => " The area below the line is filled down to zero.".to_owned(),
        (Locale::En, 1) => format!(" The area below {} is filled down to zero.", names[0]),
        (Locale::En, _) => format!(
            " The areas below {} are filled down to zero.",
            names.join(", ")
        ),
        (Locale::De, 0) => " Die Fläche unter der Linie ist bis null gefüllt.".to_owned(),
        (Locale::De, 1) => format!(" Die Fläche unter {} ist bis null gefüllt.", names[0]),
        (Locale::De, _) => format!(
            " Die Flächen unter {} sind bis null gefüllt.",
            names.join(", ")
        ),
    }
}

/// The sentence about column layers; `names` lists them, empty for a single unnamed one.
pub(crate) fn columns(locale: Locale, names: &[String]) -> String {
    match (locale, names.len()) {
        (Locale::En, 0) => " Every value is drawn as a column from zero.".to_owned(),
        (Locale::En, 1) => format!(" {} is drawn as columns from zero.", names[0]),
        (Locale::En, _) => format!(" {} are drawn as columns from zero.", names.join(", ")),
        (Locale::De, 0) => " Jeder Wert ist als Säule ab null gezeichnet.".to_owned(),
        (Locale::De, 1) => format!(" {} ist als Säulen ab null gezeichnet.", names[0]),
        (Locale::De, _) => format!(" {} sind als Säulen ab null gezeichnet.", names.join(", ")),
    }
}

/// The name of a bar or a line chart.
const fn chart_name(locale: Locale, line: bool) -> &'static str {
    match (locale, line) {
        (Locale::En, false) => "Bar chart",
        (Locale::En, true) => "Line chart",
        (Locale::De, false) => "Balkendiagramm",
        (Locale::De, true) => "Liniendiagramm",
    }
}

/// The whole description of a bar or line chart whose values are all equal.
pub(crate) fn equal_values(locale: Locale, line: bool, categories: usize, value: &str) -> String {
    let chart = chart_name(locale, line);
    match locale {
        Locale::En if categories == 1 => format!("{chart} with 1 value: {value}."),
        Locale::En => format!("{chart} with {categories} equal values: {value} each."),
        Locale::De if categories == 1 => format!("{chart} mit 1 Wert: {value}."),
        Locale::De => format!("{chart} mit {categories} gleichen Werten: jeweils {value}."),
    }
}

/// The opening sentence of a bar or line chart; `names` lists the series of a grouped chart.
pub(crate) fn categories_opening(
    locale: Locale,
    line: bool,
    categories: usize,
    series: usize,
    names: &str,
) -> String {
    let chart = chart_name(locale, line);
    match (locale, series > 1) {
        (Locale::En, true) => format!(
            "{chart} with {categories} {} and {series} series ({names}).",
            plural(categories, "category", "categories")
        ),
        (Locale::De, true) => format!(
            "{chart} mit {categories} {} und {series} Reihen ({names}).",
            plural(categories, "Kategorie", "Kategorien")
        ),
        (Locale::En, false) => format!(
            "{chart} with {categories} {}.",
            plural(categories, "category", "categories")
        ),
        (Locale::De, false) => format!(
            "{chart} mit {categories} {}.",
            plural(categories, "Kategorie", "Kategorien")
        ),
    }
}

/// The sentence about missing values of a grouped chart or a time chart, empty when none is
/// missing.
pub(crate) fn missing_values(locale: Locale, missing: usize) -> String {
    match (locale, missing) {
        (_, 0) => String::new(),
        (Locale::En, 1) => " 1 value is missing.".to_owned(),
        (Locale::En, missing) => format!(" {missing} values are missing."),
        (Locale::De, 1) => " 1 Wert fehlt.".to_owned(),
        (Locale::De, missing) => format!(" {missing} Werte fehlen."),
    }
}

/// The sentence about a stack by value: its highest and lowest total, with their categories.
pub(crate) fn stacked_totals(
    locale: Locale,
    (highest, highest_at): (&str, &str),
    (lowest, lowest_at): (&str, &str),
) -> String {
    match locale {
        Locale::En => format!(
            " The series are stacked. Highest total: {highest} ({highest_at}). Lowest total: {lowest} ({lowest_at})."
        ),
        Locale::De => format!(
            " Die Reihen sind gestapelt. Höchste Summe: {highest} ({highest_at}). Niedrigste Summe: {lowest} ({lowest_at})."
        ),
    }
}

/// The sentence about a percent stack: every bar shows shares of its category's total.
pub(crate) const fn stacked_shares(locale: Locale) -> &'static str {
    match locale {
        Locale::En => " Each bar shows the shares of the series in its category's total.",
        Locale::De => " Jeder Balken zeigt die Anteile der Reihen an der Summe seiner Kategorie.",
    }
}

/// The sentence of a time axis whose gaps are collapsed: observations sit side by side, so the
/// distance between them no longer stands for time.
pub(crate) const fn gaps_collapsed(locale: Locale) -> &'static str {
    match locale {
        Locale::En => " Gaps in time are closed up.",
        Locale::De => " Zeiträume ohne Beobachtung sind ausgelassen.",
    }
}

/// The diverging color scale of stripes and calendars, as part of a sentence.
pub(crate) fn diverging_scale(locale: Locale, reference: &str, min: &str, max: &str) -> String {
    match locale {
        Locale::En => format!(
            "on a diverging color scale around {reference} with its outermost steps at {min} and {max}"
        ),
        Locale::De => format!(
            "auf einer divergierenden Farbskala um {reference} mit den äußersten Stufen bei {min} und {max}"
        ),
    }
}

/// The opening sentence of warming stripes.
pub(crate) fn stripes_opening(locale: Locale, first: i32, last: i32, scale: &str) -> String {
    match locale {
        Locale::En if first == last => format!("Warming stripes for {first}, one stripe, {scale}."),
        Locale::De if first == last => format!("Wärmestreifen für {first}, ein Streifen, {scale}."),
        Locale::En => {
            format!("Warming stripes from {first} to {last}, one stripe per year, {scale}.")
        }
        Locale::De => {
            format!("Wärmestreifen von {first} bis {last}, ein Streifen pro Jahr, {scale}.")
        }
    }
}

/// The sentence about years of warming stripes without a value, empty when there is none.
pub(crate) fn years_without_value(locale: Locale, missing: usize) -> String {
    match (locale, missing) {
        (_, 0) => String::new(),
        (Locale::En, 1) => " 1 year has no value.".to_owned(),
        (Locale::En, missing) => format!(" {missing} years have no value."),
        (Locale::De, 1) => " 1 Jahr hat keinen Wert.".to_owned(),
        (Locale::De, missing) => format!(" {missing} Jahre haben keinen Wert."),
    }
}

/// The opening sentences of a calendar: its year, its arrangement, its scale and its coverage.
pub(crate) fn calendar_opening(
    locale: Locale,
    year: i32,
    weeks: bool,
    scale: &str,
    days: usize,
    length: i64,
) -> String {
    match locale {
        Locale::En => format!(
            "Calendar of {year} with {}, {scale}. {days} of {length} days {} a value.",
            if weeks {
                "one row per weekday and one column per week"
            } else {
                "one row per month"
            },
            plural(days, "has", "have")
        ),
        Locale::De => format!(
            "Kalender {year} mit {}, {scale}. {days} von {length} Tagen {} einen Wert.",
            if weeks {
                "einer Zeile pro Wochentag und einer Spalte pro Woche"
            } else {
                "einer Zeile pro Monat"
            },
            plural(days, "hat", "haben")
        ),
    }
}

/// The opening sentences of a range chart: its spans and their outermost ends, each given as
/// value and label.
pub(crate) fn rangebar_opening(
    locale: Locale,
    categories: usize,
    mid: bool,
    lowest: (&str, &str),
    highest: (&str, &str),
) -> String {
    match locale {
        Locale::En => format!(
            "Range chart with {categories} {}, each a span from low to high{}. Lowest low: {} ({}). Highest high: {} ({}).",
            plural(categories, "category", "categories"),
            if mid { " and a central value" } else { "" },
            lowest.0,
            lowest.1,
            highest.0,
            highest.1,
        ),
        Locale::De => format!(
            "Spannweitendiagramm mit {categories} {}, jeweils eine Spanne vom unteren zum oberen Wert{}. Niedrigster unterer Wert: {} ({}). Höchster oberer Wert: {} ({}).",
            plural(categories, "Kategorie", "Kategorien"),
            if mid { " mit einem mittleren Wert" } else { "" },
            lowest.0,
            lowest.1,
            highest.0,
            highest.1,
        ),
    }
}

/// The groups of a range bar chart, each with the labels of its spans, as `group: labels`
/// separated by semicolons.
pub(crate) fn range_groups(locale: Locale, groups: &str) -> String {
    match locale {
        Locale::En => format!(" Colors show groups: {groups}."),
        Locale::De => format!(" Farben zeigen Gruppen: {groups}."),
    }
}

/// The sentence that names the modeled spans of a range chart.
pub(crate) fn modeled_ranges(locale: Locale, labels: &str) -> String {
    match locale {
        Locale::En => format!(" Modelled, drawn hatched: {labels}."),
        Locale::De => format!(" Modelliert, schraffiert gezeichnet: {labels}."),
    }
}

/// The sentence that says what the error bars of a bar or line chart show.
pub(crate) fn error_bars(locale: Locale, line: bool) -> String {
    match (locale, line) {
        (Locale::En, false) => " Error bars show the interval from lower to upper; the table gives it for every bar.".to_owned(),
        (Locale::En, true) => " Error bars show the interval from lower to upper; the table gives it for every point.".to_owned(),
        (Locale::De, false) => " Fehlerbalken zeigen das Intervall von unten bis oben; die Tabelle nennt es für jeden Balken.".to_owned(),
        (Locale::De, true) => " Fehlerbalken zeigen das Intervall von unten bis oben; die Tabelle nennt es für jeden Punkt.".to_owned(),
    }
}

/// The overall results among the spans of a range chart, drawn as diamonds.
pub(crate) fn summary_ranges(locale: Locale, summaries: &str) -> String {
    match locale {
        Locale::En => format!(" Overall result, drawn as a diamond: {summaries}."),
        Locale::De => format!(" Gesamtergebnis, als Raute gezeichnet: {summaries}."),
    }
}

/// What the dots of a dumbbell chart mean, and the span with the biggest change between them.
pub(crate) fn dumbbell_note(locale: Locale, widest: (&str, &str)) -> String {
    match locale {
        Locale::En => format!(
            " Each row connects an open dot at the low value with a filled dot at the high value. Widest change: {} ({}).",
            widest.0, widest.1
        ),
        Locale::De => format!(
            " Jede Zeile verbindet einen offenen Punkt beim unteren mit einem gefüllten Punkt beim oberen Wert. Größte Veränderung: {} ({}).",
            widest.0, widest.1
        ),
    }
}

/// What the squares of a range chart mean.
pub(crate) fn weighted_ranges(locale: Locale) -> String {
    match locale {
        Locale::En => " The area of each square follows the weight of its span.".to_owned(),
        Locale::De => " Die Fläche jedes Quadrats folgt dem Gewicht seiner Spanne.".to_owned(),
    }
}

/// The opening sentence of a timeline: its phases and milestones, and the days it spans.
pub(crate) fn timeline_opening(
    locale: Locale,
    (phases, milestones): (usize, usize),
    (first, last): (&str, &str),
) -> String {
    let days = match locale {
        Locale::En if first == last => format!("on {first}"),
        Locale::De if first == last => format!("am {first}"),
        Locale::En => format!("from {first} to {last}"),
        Locale::De => format!("vom {first} bis zum {last}"),
    };
    match locale {
        Locale::En => format!(
            "Timeline with {phases} phase{} and {milestones} milestone{} {days}.",
            plural(phases, "", "s"),
            plural(milestones, "", "s"),
        ),
        Locale::De => format!(
            "Zeitstrahl mit {phases} {} und {milestones} {} {days}.",
            plural(phases, "Phase", "Phasen"),
            plural(milestones, "Meilenstein", "Meilensteinen"),
        ),
    }
}

/// One item of a timeline as a sentence: its days, and what it follows.
pub(crate) fn timeline_item(locale: Locale, label: &str, days: &str, follows: &[&str]) -> String {
    let after = match (locale, follows.is_empty()) {
        (_, true) => String::new(),
        (Locale::En, false) => format!(", after {}", follows.join(" and ")),
        (Locale::De, false) => format!(", nach {}", follows.join(" und ")),
    };
    format!("{label}: {days}{after}.")
}

/// The days that matter, drawn as lines across the timeline.
pub(crate) fn timeline_markers(locale: Locale, markers: &str) -> String {
    match locale {
        Locale::En => format!(" Marked days: {markers}."),
        Locale::De => format!(" Markierte Tage: {markers}."),
    }
}

/// What a waterfall shows: its steps, where it ends, and its biggest rise and fall.
pub(crate) fn waterfall_summary(
    locale: Locale,
    (steps, end): (usize, &str),
    rise: Option<(&str, String)>,
    fall: Option<(&str, String)>,
) -> String {
    let (rise_word, fall_word) = match locale {
        Locale::En => ("Biggest rise", "Biggest fall"),
        Locale::De => ("Größter Anstieg", "Größter Rückgang"),
    };
    let mut text = match locale {
        Locale::En => format!("Waterfall with {steps} steps, ending at {end}."),
        Locale::De => format!("Wasserfall mit {steps} Schritten, endend bei {end}."),
    };
    for (word, entry) in [(rise_word, rise), (fall_word, fall)] {
        if let Some((label, value)) = entry {
            write!(text, " {word}: {label} ({value}).").expect("writing to String cannot fail");
        }
    }
    text
}

/// What a slope chart shows: the series compared between two categories, each from its first
/// value to its second, and the biggest rise and fall.
pub(crate) fn slope_summary(
    locale: Locale,
    (series, from, to): (usize, &str, &str),
    changes: &str,
    (rise, fall): (Option<&str>, Option<&str>),
) -> String {
    let (rise_word, fall_word) = match locale {
        Locale::En => ("Largest rise", "Largest fall"),
        Locale::De => ("Größter Anstieg", "Größter Rückgang"),
    };
    let mut ends = String::new();
    for (word, name) in [(rise_word, rise), (fall_word, fall)] {
        if let Some(name) = name {
            write!(ends, " {word}: {name}.").expect("writing to String cannot fail");
        }
    }
    match locale {
        Locale::En => {
            format!("Slope chart of {series} series from {from} to {to}: {changes}.{ends}")
        }
        Locale::De => {
            format!("Steigungsdiagramm von {series} Reihen von {from} nach {to}: {changes}.{ends}")
        }
    }
}

/// What a rank chart shows: the rank of every series in every category, 1 for the largest value,
/// and the biggest rise and fall in rank between the first category and the last.
pub(crate) fn rank_summary(
    locale: Locale,
    (series, categories, from, to): (usize, usize, &str, &str),
    ranks: &str,
    (rise, fall): (Option<&str>, Option<&str>),
) -> String {
    let (rise_word, fall_word) = match locale {
        Locale::En => ("Largest rise in rank", "Largest fall in rank"),
        Locale::De => ("Größter Aufstieg im Rang", "Größter Abstieg im Rang"),
    };
    let mut ends = String::new();
    for (word, name) in [(rise_word, rise), (fall_word, fall)] {
        if let Some(name) = name {
            write!(ends, " {word}: {name}.").expect("writing to String cannot fail");
        }
    }
    match locale {
        Locale::En => format!(
            "Rank chart of {series} series in {categories} categories from {from} to {to}; rank 1 is the largest value. Ranks per category: {ranks}.{ends}"
        ),
        Locale::De => format!(
            "Rangdiagramm von {series} Reihen in {categories} Kategorien von {from} bis {to}; Rang 1 ist der größte Wert. Ränge je Kategorie: {ranks}.{ends}"
        ),
    }
}

/// What a heatmap of values shows: its size, what the colors stand for, both ends of the scale
/// with the cell that holds them, and the cells without a value.
pub(crate) fn heatmap_values(
    locale: Locale,
    (rows, columns): (usize, usize),
    name: &str,
    ((low, lowest), (high, highest)): ((&str, &str), (&str, &str)),
    missing: usize,
) -> String {
    let rest = match (locale, missing) {
        (_, 0) => String::new(),
        (Locale::En, missing) => format!(" {missing} without a value."),
        (Locale::De, missing) => format!(" {missing} ohne Wert."),
    };
    match locale {
        Locale::En => format!(
            "Heatmap of {rows} rows by {columns} columns. Color shows {name}, from {low} (lowest: {lowest}) to {high} (highest: {highest}).{rest}"
        ),
        Locale::De => format!(
            "Heatmap aus {rows} Zeilen und {columns} Spalten. Die Farbe zeigt {name}, von {low} (am niedrigsten: {lowest}) bis {high} (am höchsten: {highest}).{rest}"
        ),
    }
}

/// What a heatmap of categories shows: its size, how many cells each category has, and the cells
/// without a value.
pub(crate) fn heatmap_categories(
    locale: Locale,
    (rows, columns): (usize, usize),
    counts: &str,
    missing: usize,
) -> String {
    let rest = match (locale, missing) {
        (_, 0) => String::new(),
        (Locale::En, missing) => format!(" {missing} without a value."),
        (Locale::De, missing) => format!(" {missing} ohne Wert."),
    };
    match locale {
        Locale::En => format!(
            "Heatmap of {rows} rows by {columns} columns, each cell one category. Cells by category: {counts}.{rest}"
        ),
        Locale::De => format!(
            "Heatmap aus {rows} Zeilen und {columns} Spalten, jede Zelle eine Kategorie. Zellen je Kategorie: {counts}.{rest}"
        ),
    }
}

/// What the percentages between the bars of a funnel mean.
pub(crate) const fn funnel_note(locale: Locale) -> &'static str {
    match locale {
        Locale::En => "Between the bars: the share kept from the stage before.",
        Locale::De => "Zwischen den Balken: der Anteil der vorigen Stufe.",
    }
}

/// What a funnel shows: its stages, both ends, the share that is left, every stage with its rate,
/// and the biggest drop.
pub(crate) fn funnel_summary(
    locale: Locale,
    stages: usize,
    ((first, first_value), (last, last_value)): ((&str, &str), (&str, &str)),
    overall: &str,
    stages_list: &str,
    drop: Option<(&str, &str, &str)>,
) -> String {
    let drop = match (locale, drop) {
        (_, None) => String::new(),
        (Locale::En, Some((from, to, rate))) => {
            format!(" The biggest drop is from {from} to {to}: {rate} remain.")
        }
        (Locale::De, Some((from, to, rate))) => {
            format!(" Der größte Verlust liegt zwischen {from} und {to}: {rate} bleiben.")
        }
    };
    match locale {
        Locale::En => format!(
            "Funnel of {stages} stages, from {first} ({first_value}) to {last} ({last_value}): {overall} of the first stage remain. Stages, with the share of the stage before: {stages_list}.{drop}"
        ),
        Locale::De => format!(
            "Trichter aus {stages} Stufen, von {first} ({first_value}) bis {last} ({last_value}): {overall} der ersten Stufe bleiben. Stufen, mit dem Anteil der vorigen Stufe: {stages_list}.{drop}"
        ),
    }
}

/// What a pyramid shows: its levels from the top, with their values if it has them.
pub(crate) fn pyramid_summary(locale: Locale, levels: usize, list: &str) -> String {
    match locale {
        Locale::En => format!("Pyramid of {levels} levels, from the top: {list}."),
        Locale::De => format!("Pyramide aus {levels} Ebenen, von oben: {list}."),
    }
}

/// What a radar chart shows: its axes and how many series it draws.
pub(crate) fn radar_summary(locale: Locale, (axes, series): (usize, usize), list: &str) -> String {
    match locale {
        Locale::En => {
            format!("Radar chart of {axes} axes ({list}) with {series} series.")
        }
        Locale::De => format!(
            "Netzdiagramm aus {axes} Achsen ({list}) mit {series} {}.",
            plural(series, "Reihe", "Reihen")
        ),
    }
}

/// Where one series of a radar chart stands highest and where lowest.
pub(crate) fn radar_series(
    locale: Locale,
    name: &str,
    ((strongest, high), (weakest, low)): ((&str, &str), (&str, &str)),
) -> String {
    match locale {
        Locale::En => {
            format!("{name}: strongest on {strongest} ({high}), weakest on {weakest} ({low}).")
        }
        Locale::De => format!(
            "{name}: am stärksten bei {strongest} ({high}), am schwächsten bei {weakest} ({low})."
        ),
    }
}

/// The words after a rate in the tooltip of a funnel stage.
pub(crate) const fn of_previous_stage(locale: Locale) -> &'static str {
    match locale {
        Locale::En => "of the stage before",
        Locale::De => "der vorigen Stufe",
    }
}

/// What a polar chart shows: its categories, the highest and the lowest, and the outer ring.
pub(crate) fn polar_summary(
    locale: Locale,
    (points, labels): (usize, &str),
    ((high, highest), (low, lowest)): ((&str, &str), (&str, &str)),
    (name, ring): (&str, &str),
) -> String {
    match locale {
        Locale::En => format!(
            "Polar chart of {points} categories, from the top clockwise: {labels}. Highest: {high} ({highest}); lowest: {low} ({lowest}). {name} runs from 0 at the center to {ring} at the outer ring."
        ),
        Locale::De => format!(
            "Polardiagramm aus {points} Kategorien, von oben im Uhrzeigersinn: {labels}. Höchster Wert: {high} ({highest}); niedrigster: {low} ({lowest}). {name} reicht von 0 in der Mitte bis {ring} am äußeren Ring."
        ),
    }
}

/// What a mosaic chart shows: its size and, for every column, its share of the whole and the share
/// of its segments.
pub(crate) fn mosaic_summary(
    locale: Locale,
    (columns, segments, total): (usize, usize, &str),
    list: &str,
) -> String {
    match locale {
        Locale::En => format!(
            "Mosaic chart of {columns} columns and {segments} segments, {total} in all. The width of a column is its share of the whole; its segments are shares of the column. {list}."
        ),
        Locale::De => format!(
            "Mosaikdiagramm aus {columns} Spalten und {segments} Segmenten, insgesamt {total}. Die Breite einer Spalte ist ihr Anteil am Ganzen; ihre Segmente sind Anteile der Spalte. {list}."
        ),
    }
}

/// The tooltip of a segment of a mosaic chart.
pub(crate) fn mosaic_tooltip(
    locale: Locale,
    (column, segment, value): (&str, &str, &str),
    (of_column, of_whole): (&str, &str),
) -> String {
    match locale {
        Locale::En => {
            format!(
                "{column}, {segment}: {value} ({of_column} of the column, {of_whole} of the whole)"
            )
        }
        Locale::De => {
            format!("{column}, {segment}: {value} ({of_column} der Spalte, {of_whole} des Ganzen)")
        }
    }
}

/// What the size of the points of a scatter plot shows: its name, both ends and the largest point.
pub(crate) fn scatter_sizes(
    locale: Locale,
    name: &str,
    (low, high): (&str, &str),
    largest: &str,
) -> String {
    match locale {
        Locale::En => format!(
            "The area of a point shows {name}, from {low} to {high}; the largest is {largest}."
        ),
        Locale::De => format!(
            "Die Fläche eines Punktes zeigt {name}, von {low} bis {high}; am größten ist {largest}."
        ),
    }
}

/// What a waffle shows: its squares, what one stands for, and every part.
pub(crate) fn waffle_summary(locale: Locale, (squares, each): (u32, &str), parts: &str) -> String {
    match locale {
        Locale::En => format!(
            "Waffle chart of {squares} squares, each standing for {each}. Parts, as value (share, squares): {parts}."
        ),
        Locale::De => format!(
            "Waffeldiagramm aus {squares} Feldern, jedes für {each}. Teile als Wert (Anteil, Felder): {parts}."
        ),
    }
}

/// What a point-and-figure chart shows: its columns and box size, how many rise and fall, the
/// values they span, and the last column.
pub(crate) fn pointfigure_summary(
    locale: Locale,
    (columns, box_size): (usize, &str),
    (rising, falling): (usize, usize),
    (lowest, highest): (&str, &str),
    (last_rises, last_low, last_high, last_boxes): (bool, &str, &str, usize),
) -> String {
    match locale {
        Locale::En => {
            let count = |count: usize, one: &str, many: &str| {
                format!("{count} {}", if count == 1 { one } else { many })
            };
            format!(
                "Point-and-figure chart of {}, box size {box_size}: {} of X (rising) and {} of O (falling), between {lowest} and {highest}. The last column is {} from {last_low} to {last_high} ({}).",
                count(columns, "column", "columns"),
                count(rising, "column", "columns"),
                count(falling, "column", "columns"),
                if last_rises { "X" } else { "O" },
                count(last_boxes, "box", "boxes"),
            )
        }
        Locale::De => {
            let columns_word = |count: usize| {
                if count == 1 {
                    format!("{count} Spalte")
                } else {
                    format!("{count} Spalten")
                }
            };
            format!(
                "Point-and-Figure-Diagramm aus {}, Kästchengröße {box_size}: {} X (steigend) und {} O (fallend), zwischen {lowest} und {highest}. Die letzte Spalte ist {} von {last_low} bis {last_high} ({last_boxes} Kästchen).",
                columns_word(columns),
                columns_word(rising),
                columns_word(falling),
                if last_rises { "X" } else { "O" },
            )
        }
    }
}

/// The highlighted ranges of columns of a point-and-figure chart, each as its columns and its
/// label, after a heading.
pub(crate) fn pointfigure_highlights(locale: Locale, ranges: &[(usize, usize, &str)]) -> String {
    let list: Vec<String> = ranges
        .iter()
        .map(|(from, to, label)| match (locale, from == to) {
            (Locale::En, true) => format!("column {from} ({label})"),
            (Locale::En, false) => format!("columns {from} to {to} ({label})"),
            (Locale::De, true) => format!("Spalte {from} ({label})"),
            (Locale::De, false) => format!("Spalten {from} bis {to} ({label})"),
        })
        .collect();
    match locale {
        Locale::En => format!(" Highlighted: {}.", list.join("; ")),
        Locale::De => format!(" Hervorgehoben: {}.", list.join("; ")),
    }
}

/// What a parliament chart shows: its seats and parties, with every party, and the majority.
pub(crate) fn parliament_summary(
    locale: Locale,
    (seats, parties): (u32, usize),
    list: &str,
    majority: Option<u32>,
) -> String {
    let majority = match (locale, majority) {
        (_, None) => String::new(),
        (Locale::En, Some(seats)) => format!(" A majority takes {seats} seats."),
        (Locale::De, Some(seats)) => format!(" Eine Mehrheit braucht {seats} Sitze."),
    };
    match locale {
        Locale::En => format!(
            "Parliament with {seats} seats and {parties} part{}: {list}.{majority}",
            plural(parties, "y", "ies")
        ),
        Locale::De => format!(
            "Parlament mit {seats} Sitzen und {parties} {}: {list}.{majority}",
            plural(parties, "Partei", "Parteien")
        ),
    }
}

/// The parties that govern together, their seats and whether those are a majority.
pub(crate) fn parliament_coalition(
    locale: Locale,
    parties: &str,
    seats: u32,
    majority: bool,
) -> String {
    match (locale, majority) {
        (Locale::En, true) => format!("Coalition {parties}: {seats} seats, a majority."),
        (Locale::En, false) => format!("Coalition {parties}: {seats} seats, no majority."),
        (Locale::De, true) => format!("Koalition {parties}: {seats} Sitze, eine Mehrheit."),
        (Locale::De, false) => format!("Koalition {parties}: {seats} Sitze, keine Mehrheit."),
    }
}

/// How much of a phase is done, as a percentage; only a finished phase rounds to 100.
pub(crate) fn percent_done(locale: Locale, progress: f64) -> String {
    let highest = if progress < 1.0 { 99.0 } else { 100.0 };
    let percent = (progress * 100.0).round().min(highest);
    match locale {
        Locale::En => format!("{percent}% done"),
        Locale::De => format!("{percent} % erledigt"),
    }
}

/// What a Sankey diagram shows: its nodes, links and total, and its biggest links.
pub(crate) fn sankey_summary(
    locale: Locale,
    (nodes, links): (usize, usize),
    total: &str,
    largest: &str,
) -> String {
    match locale {
        Locale::En => format!(
            "Sankey diagram of {nodes} nodes and {links} link{}; {total} enter it. Biggest links: {largest}.",
            plural(links, "", "s")
        ),
        Locale::De => format!(
            "Sankey-Diagramm aus {nodes} Knoten und {links} {}; {total} fließen hinein. Größte Verbindungen: {largest}.",
            plural(links, "Verbindung", "Verbindungen")
        ),
    }
}

/// What a treemap shows: its items and total, the biggest ones, and the shares of its groups.
pub(crate) fn treemap_summary(
    locale: Locale,
    (items, total): (usize, &str),
    largest: &str,
    groups: &str,
) -> String {
    let groups = match (locale, groups.is_empty()) {
        (_, true) => String::new(),
        (Locale::En, false) => format!(" Groups: {groups}."),
        (Locale::De, false) => format!(" Gruppen: {groups}."),
    };
    match locale {
        Locale::En => format!(
            "Treemap of {items} item{}, together {total}; the rectangle of each has the area of its value. Largest: {largest}.{groups}",
            plural(items, "", "s")
        ),
        Locale::De => format!(
            "Treemap aus {items} {}, zusammen {total}; die Fläche jedes Rechtecks folgt seinem Wert. Am größten: {largest}.{groups}",
            plural(items, "Eintrag", "Einträgen")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CandleSummary, SharedAxis, TimeForm, bands, candles, multiples_opening, panel_bars_opening,
        panes, time_opening,
    };
    use crate::spec::Locale;

    #[test]
    fn a_chart_with_candles_is_a_candlestick_chart_and_counts_them() {
        let names = ["Price".to_owned(), "Average".to_owned()];
        assert_eq!(
            time_opening(
                Locale::En,
                TimeForm::Candles { counted: true },
                1,
                "from Bar 0 to 0",
                &[],
                false
            ),
            "Candlestick chart with 1 candle from Bar 0 to 0."
        );
        assert_eq!(
            time_opening(
                Locale::De,
                TimeForm::Candles { counted: true },
                150,
                "von Bar 0 bis 149",
                &names,
                false
            ),
            "Kerzendiagramm mit 150 Kerzen von Bar 0 bis 149 und 2 Reihen (Price, Average)."
        );
        // A line reaches beyond the candles: the positions are points again.
        assert_eq!(
            time_opening(
                Locale::De,
                TimeForm::Candles { counted: false },
                160,
                "von 0 bis 159",
                &[],
                false
            ),
            "Kerzendiagramm mit 160 Punkten von 0 bis 159."
        );
        assert_eq!(
            time_opening(Locale::En, TimeForm::Line, 9, "from 0 to 8", &[], false),
            "Line chart with 9 points from 0 to 8."
        );
        assert_eq!(
            multiples_opening(
                Locale::De,
                TimeForm::Line,
                &["A".to_owned()],
                "von 0 bis 8",
                &[],
                true
            ),
            "Liniendiagramm in 1 Feld (A) mit gemeinsamer Werteachse, jeweils von 0 bis 8."
        );
    }

    #[test]
    fn stacked_panes_name_the_axis_they_share() {
        let labels = ["Price".to_owned(), "Volume".to_owned()];
        assert_eq!(
            panes(Locale::En, &labels, SharedAxis::Time),
            " 2 stacked panes on one time axis: Price, Volume."
        );
        assert_eq!(
            panes(Locale::En, &labels, SharedAxis::Numeric(Some("Bar"))),
            " 2 stacked panes on one shared axis (Bar): Price, Volume."
        );
        assert_eq!(
            panes(Locale::De, &labels, SharedAxis::Numeric(Some("Bar"))),
            " 2 übereinanderliegende Teildiagramme auf einer gemeinsamen Achse (Bar): Price, Volume."
        );
        assert_eq!(
            panes(Locale::De, &labels, SharedAxis::Numeric(None)),
            " 2 übereinanderliegende Teildiagramme auf einer gemeinsamen Achse: Price, Volume."
        );
    }

    #[test]
    fn candles_lie_on_a_date_or_at_a_position() {
        let summary = |name, numeric| CandleSummary {
            name,
            numeric,
            open: ("100", "Bar 0"),
            close: ("105", "Bar 3"),
            change: "+5",
            percent: Some("+5.0%"),
            high: ("106", "Bar 3"),
            low: ("99", "Bar 0"),
        };
        assert_eq!(
            candles(Locale::En, &summary(Some("Price"), true)),
            " Price: open 100 at Bar 0, close 105 at Bar 3, a change of +5 (+5.0%); high 106 at Bar 3, low 99 at Bar 0."
        );
        assert!(candles(Locale::En, &summary(None, true)).starts_with(" Open 100 at Bar 0, "));
        assert_eq!(
            candles(Locale::De, &summary(Some("Kurs"), true)),
            " Kurs: Eröffnung 100 bei Bar 0, Schluss 105 bei Bar 3, Veränderung +5 (+5.0%); Hoch 106 bei Bar 3, Tief 99 bei Bar 0."
        );
        assert!(
            candles(Locale::En, &summary(Some("Price"), false))
                .starts_with(" Price: opened at 100 on Bar 0 and closed at 105 on Bar 3")
        );
        assert!(
            candles(Locale::De, &summary(None, false)).starts_with(" Eröffnung 100 am Bar 0, ")
        );
    }

    #[test]
    fn panels_are_named_in_plain_words() {
        let two = ["A".to_owned(), "B".to_owned()];
        assert_eq!(
            multiples_opening(
                Locale::En,
                TimeForm::Time,
                &two,
                "from 2000 to 2050",
                &[],
                true
            ),
            "Time chart in 2 panels (A, B) with a shared value axis, each from 2000 to 2050."
        );
        assert_eq!(
            multiples_opening(
                Locale::De,
                TimeForm::Time,
                &two,
                "von 2000 bis 2050",
                &[],
                false
            ),
            "Zeitreihe in 2 Feldern (A, B) mit je eigener Werteachse, jeweils von 2000 bis 2050."
        );
        let one = ["A".to_owned()];
        assert!(
            multiples_opening(
                Locale::En,
                TimeForm::Time,
                &one,
                "from 2000 to 2050",
                &[],
                true
            )
            .starts_with("Time chart in 1 panel (A)")
        );
        assert!(
            multiples_opening(
                Locale::De,
                TimeForm::Time,
                &one,
                "von 2000 bis 2050",
                &[],
                true
            )
            .starts_with("Zeitreihe in 1 Feld (A)")
        );
        assert_eq!(
            panel_bars_opening(Locale::En, 2, 3),
            "Bar chart in 2 panels over 3 categories, each with its own value axis."
        );
        assert_eq!(
            panel_bars_opening(Locale::De, 2, 1),
            "Balkendiagramm in 2 Feldern über 1 Kategorie, jedes mit eigener Wertachse."
        );
    }

    #[test]
    fn bands_agree_with_the_number_of_lines() {
        assert_eq!(
            bands(Locale::En, 1, true),
            " One line has a shaded band from its lower to its upper bound, hatched where modelled; the data table lists both."
        );
        assert_eq!(
            bands(Locale::En, 2, false),
            " Lines have a shaded band from their lower to their upper bound; the data table lists both."
        );
        assert!(bands(Locale::De, 2, false).starts_with(" Linien haben je ein schattiertes Band"));
    }
}
