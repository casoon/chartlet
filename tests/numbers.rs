//! Every example at several widths, with and without a logarithmic or exact axis: whatever renders
//! has finite coordinates and no negative size. A specification may be refused, never drawn wrong.

use std::fs;
use std::path::Path;

use chartlet::{RenderFormat, RenderOptions, render_json};
use serde_json::{Value, json};

/// The first attribute that holds a number no chart can have.
fn bad_number(svg: &str) -> Option<&str> {
    svg.split('<').find(|tag| {
        let tag = tag.split('>').next().unwrap_or_default();
        tag.split('"').skip(1).step_by(2).any(|value| {
            value
                .split([' ', ',', '(', ')'])
                .any(|part| matches!(part, "NaN" | "inf" | "-inf"))
        }) || [" width=\"-", " height=\"-", " r=\"-"]
            .iter()
            .any(|size| tag.contains(size))
    })
}

/// The example as it is, narrow and wide, and with other value axes.
fn variants(example: &Value) -> Vec<(String, Value)> {
    let mut variants = Vec::new();
    for width in [240, 480, 1200] {
        let mut spec = example.clone();
        spec["width"] = json!(width);
        variants.push((format!("width {width}"), spec));
    }
    for axis in [
        json!({ "scale": "log" }),
        json!({ "min": 0, "max": 1_000_000, "exact": true }),
        json!({ "reverse": true }),
    ] {
        let mut spec = example.clone();
        match spec["panes"].as_array_mut() {
            Some(panes) => panes
                .iter_mut()
                .for_each(|pane| pane["valueAxis"] = axis.clone()),
            None => spec["valueAxis"] = axis.clone(),
        }
        variants.push((axis.to_string(), spec));
    }
    variants
}

#[test]
fn whatever_renders_has_finite_coordinates_and_sizes() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut rendered = 0;
    let mut failures = Vec::new();
    for entry in fs::read_dir(&dir).expect("examples/ is readable") {
        let path = entry.expect("examples/ entry").path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy();
        let example: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        for (variant, spec) in variants(&example) {
            let options = RenderOptions::default();
            if let Ok(output) = render_json(&spec.to_string(), RenderFormat::Svg, &options) {
                rendered += 1;
                if let Some(tag) = bad_number(&output.content) {
                    failures.push(format!("{name}, {variant}: <{tag}"));
                }
            }
        }
    }
    assert!(rendered > 300, "only {rendered} variants rendered");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_check_finds_a_bad_number() {
    assert!(bad_number(r#"<svg><rect x="1" height="inf"/></svg>"#).is_some());
    assert!(bad_number(r#"<svg><rect width="-2"/></svg>"#).is_some());
    assert!(bad_number(r#"<svg><path d="M1 NaN"/></svg>"#).is_some());
    assert!(bad_number(r#"<svg><text x="-3">inf</text></svg>"#).is_none());
}
