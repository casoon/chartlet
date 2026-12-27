use super::*;

const PANEL_BARS: &str = r#"{"schemaVersion": 1, "type": "multiples", "title": "Benchmarks", "width": 900, "height": 400,
        "categories": ["A", "B", "C"],
        "panes": [
            {"title": "Speed", "values": [10, 20, 30], "valueAxis": {"unit": "req/s"}},
            {"title": "Memory", "values": [5, null, 3], "valueAxis": {"unit": "MB"}}
        ]}"#;

#[test]
fn small_multiples_of_bars_have_a_value_axis_per_panel_and_say_so_in_text() {
    let output = render_ok(PANEL_BARS);
    assert!(output.warnings.is_empty(), "{:?}", output.warnings);
    let svg = &output.content;
    // Two panels of two and three bars; the missing value has none.
    assert_eq!(svg.matches("class=\"chartlet-bar\"").count(), 5);
    assert!(svg.contains(">req/s</text>") && svg.contains(">MB</text>"));
    assert!(svg.contains("<title>A – Speed: 10</title>"));
    assert!(svg.contains(
        "Bar chart in 2 panels over 3 categories, each with its own value axis. Speed: Highest 30 req/s (C), Lowest 10 req/s (A). Memory: Highest 5 MB (A), Lowest 3 MB (C)."
    ));
    let html = render_json(PANEL_BARS, RenderFormat::Html, &RenderOptions::default()).unwrap();
    assert!(html.content.contains(
        "<th scope=\"col\">Category</th><th scope=\"col\">Speed (req/s)</th><th scope=\"col\">Memory (MB)</th>"
    ));
    assert!(
        html.content
            .contains("<th scope=\"row\">B</th><td>20</td><td>Missing</td>")
    );
}

#[test]
fn small_multiples_of_bars_are_validated_by_name() {
    for (from, to, code, path) in [
        (
            r#""values": [10, 20, 30]"#,
            r#""values": [10, 20]"#,
            "series_length_mismatch",
            "/panes/0/values",
        ),
        (
            r#""values": [5, null, 3]"#,
            r#""values": [null, null, null]"#,
            "empty_data",
            "/panes/1/values",
        ),
        (
            r#""title": "Memory""#,
            r#""title": "Speed""#,
            "duplicate_title",
            "/panes/1/title",
        ),
        (
            r#""categories": ["A", "B", "C"]"#,
            r#""categories": ["A", "A", "C"]"#,
            "duplicate_label",
            "/categories/1",
        ),
        (
            r#""title": "Benchmarks""#,
            r#""title": "Benchmarks", "valueAxis": {"unit": "ms"}"#,
            "option_not_supported",
            "/valueAxis",
        ),
        (
            r#""title": "Speed", "values": [10, 20, 30]"#,
            r#""title": "Speed", "values": [10, 20, 30], "layers": [{"mark": "line", "points": []}]"#,
            "option_not_supported",
            "/panes/0/layers",
        ),
    ] {
        let json = PANEL_BARS.replace(from, to);
        let error = render_json(&json, RenderFormat::Svg, &RenderOptions::default()).unwrap_err();
        assert_eq!((error.code, error.path.as_str()), (code, path), "{from}");
    }
    // Values belong to bars: a time chart's panels take layers.
    let time = r#"{"schemaVersion": 1, "type": "multiples", "title": "T", "width": 600, "height": 300,
            "panes": [{"title": "A", "values": [1], "layers": []}, {"title": "B", "layers": []}]}"#;
    let error = render_json(time, RenderFormat::Svg, &RenderOptions::default()).unwrap_err();
    assert_eq!(error.code, "option_not_supported");
    assert_eq!(error.path, "/panes/0/values");
}

#[test]
fn small_multiples_share_one_scale_and_one_legend() {
    let spec = multiples(
        &[
            panel("Energy", 2.0),
            panel("Industry", 1.0),
            panel("Transport", 0.5),
        ]
        .join(","),
    );
    let output = render_ok(&spec);
    let svg = &output.content;
    assert!(output.warnings.is_empty(), "{:?}", output.warnings);
    assert!(svg.contains("class=\"chartlet-root chartlet-multiples\""));
    for title in ["Energy", "Industry", "Transport"] {
        assert!(svg.contains(&format!(">{title}</text>")));
    }
    // One shared scale: the top tick of the largest panel appears in every panel.
    assert_eq!(svg.matches(">30</text>").count(), 3);
    // One legend entry per name, not per panel; the same name keeps its color everywhere.
    assert_eq!(svg.matches("class=\"chartlet-legend\"").count(), 2);
    assert!(svg.contains(">Pathway (modelled)<"));
    assert_eq!(
        svg.matches("chartlet-line chartlet-line-modeled chartlet-line-series-2")
            .count(),
        // Three panels and the legend sample.
        4
    );
    assert!(svg.contains("<title>2050 – Industry · Pathway: 0 (range 0 to 2)</title>"));
    assert!(svg.contains(
        "Time chart in 3 panels (Energy, Industry, Transport) with a shared value axis, each from 2000 to 2050, showing History, Pathway (modelled)."
    ));
    let html = render_json(&spec, RenderFormat::Html, &RenderOptions::default()).unwrap();
    assert!(
        html.content
            .contains("<th scope=\"col\">Energy · History</th>")
    );
    assert!(
        html.content
            .contains("<th scope=\"col\">Transport · Pathway (upper)</th>")
    );
}

#[test]
fn a_long_shared_value_axis_title_wraps_above_the_panels() {
    let title = "Emissionen je Sektor in Millionen Tonnen Kohlendioxid-Äquivalent";
    let spec = multiples(&[panel("Energy", 2.0), panel("Industry", 1.0)].join(","))
        .replace("\"Emissions\"", &format!("\"{title}\""))
        .replacen('{', r#"{"mobile": {"width": 320},"#, 1);
    let options = RenderOptions {
        variant: Variant::Mobile,
        ..RenderOptions::default()
    };
    let output = render_json(&spec, RenderFormat::Svg, &options).unwrap();
    assert!(
        output
            .warnings
            .iter()
            .all(|warning| warning.path != "/valueAxis/title"),
        "{:?}",
        output.warnings
    );
    let lines = placed_texts(&output.content, "chartlet-axis-title");
    assert!(lines.len() > 1, "{lines:?}");
    let words: Vec<&str> = lines.iter().map(|(_, _, line)| line.as_str()).collect();
    assert_eq!(words.join(" "), title);
    // The panels start below the last line.
    let first_panel = placed_texts(&output.content, "chartlet-panel-title");
    assert!(
        first_panel[0].1 > lines[lines.len() - 1].1 + 12.0,
        "{first_panel:?}"
    );
}

#[test]
fn small_multiples_are_validated_by_name() {
    let two = [panel("A", 1.0), panel("B", 1.0)].join(",");
    assert_eq!(
        render_err(&multiples(&panel("A", 1.0))),
        ("not_enough_panes", "/panes".to_owned())
    );
    assert_eq!(
        render_err(&multiples(&two.replacen("\"title\": \"A\", ", "", 1))),
        ("missing_title", "/panes/0/title".to_owned())
    );
    assert_eq!(
        render_err(&multiples(
            &two.replace("\"title\": \"B\"", "\"title\": \"A\"")
        )),
        ("duplicate_title", "/panes/1/title".to_owned())
    );
    assert_eq!(
        render_err(&multiples(&two.replacen(
            "\"title\": \"A\",",
            "\"title\": \"A\", \"valueAxis\": {\"title\": \"Own\"},",
            1
        ))),
        ("option_not_supported", "/panes/0/valueAxis".to_owned())
    );
    let columns = multiples(&two).replace(
        "\"type\": \"multiples\",",
        "\"type\": \"multiples\", \"columns\": 7,",
    );
    assert_eq!(
        render_err(&columns),
        ("invalid_columns", "/columns".to_owned())
    );
    let thirteen = (0..13)
        .map(|index| panel(&format!("P{index}"), 1.0))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(
        render_err(&multiples(&thirteen)),
        ("too_many_panes", "/panes".to_owned())
    );
    let titled = TIME.replace(
        "\"valueAxis\": {\"title\": \"Orders\"},",
        "\"title\": \"Pane\",",
    );
    assert_eq!(
        render_err(&titled),
        ("option_not_supported", "/panes/0/title".to_owned())
    );
}

#[test]
fn a_panel_of_bars_writes_the_title_of_its_value_axis_with_the_unit() {
    let svg =
        render_ok(&PANEL_BARS.replace(r#""unit": "MB""#, r#""title": "Peak use", "unit": "MB""#))
            .content;
    assert!(svg.contains(">Peak use (MB)</text>"), "{svg}");
    let svg = render_ok(&PANEL_BARS.replace(r#""unit": "MB""#, r#""title": "Peak use""#)).content;
    assert!(svg.contains(">Peak use</text>"), "{svg}");
}

#[test]
fn narrow_panels_of_bars_grow_the_canvas_instead_of_turning_inside_out() {
    let narrow = PANEL_BARS.replace(
        r#""width": 900"#,
        r#""width": 240, "showValues": true, "columns": 2"#,
    );
    let output = render_ok(&narrow);
    let codes: Vec<&str> = output.warnings.iter().map(|warning| warning.code).collect();
    assert!(codes.contains(&"value_labels_omitted"), "{codes:?}");
    assert!(!output.content.contains("class=\"chartlet-value\""));
    // Longer bars reach further right: the first and the third of the first panel.
    let ends: Vec<f64> = output
        .content
        .split("<rect ")
        .filter(|rect| rect.contains("class=\"chartlet-bar\""))
        .map(|rect| {
            let read = |name: &str| -> f64 {
                let rest = rect.split(&format!("{name}=\"")).nth(1).expect("present");
                rest.split('"').next().unwrap().parse().expect("a number")
            };
            read("x") + read("width")
        })
        .collect();
    assert!(ends[0] + 5.0 < ends[2], "{ends:?}");

    let three = narrow
        .replace(r#""columns": 2"#, r#""columns": 3"#)
        .replace(
            r#""panes": ["#,
            r#""panes": [{"title": "Start", "values": [1, 2, 3]},"#,
        );
    let output = render_ok(&three);
    assert!(
        output
            .warnings
            .iter()
            .any(|warning| (warning.code, warning.path.as_str()) == ("canvas_too_small", "/width")),
        "{:?}",
        output.warnings
    );
}
