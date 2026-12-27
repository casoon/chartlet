//! What a diagram draws lies on its canvas, and no text or box is drawn over another.

use super::*;
use crate::{
    error::ChartWarning,
    scene::{Element, Scene, TextAnchor},
};

/// A box on the page: left, top, right, bottom.
type Area = (f64, f64, f64, f64);

fn scene(json: &str) -> (Scene, Vec<ChartWarning>) {
    let spec = ChartSpec::from_json(json).expect("a specification");
    spec.validate().expect("a valid specification");
    let (mut warnings, metrics) = (Vec::new(), &BuiltinMetrics);
    let layout = if spec.flow.is_some() {
        crate::flow::layout
    } else if spec.classes.is_some() {
        crate::classes::layout
    } else if spec.architecture.is_some() {
        crate::architecture::layout
    } else if spec.sankey.is_some() {
        crate::sankey::layout
    } else if spec.plan.is_some() {
        crate::plan::layout
    } else if spec.valuemap.is_some() {
        crate::valuemap::layout
    } else if spec.sequence.is_some() {
        crate::sequence::layout
    } else if spec.kanban.is_some() {
        crate::kanban::layout
    } else {
        crate::tree::layout
    };
    let scene = layout(&spec, &mut warnings, metrics);
    (scene, warnings)
}

/// The size a class is set in, for the texts these tests look at.
fn size(class: &str) -> f64 {
    match class {
        "chartlet-title" => 20.0,
        // Bold letters run wider than the regular ones that are measured.
        "chartlet-kan-head" => 13.0 * 1.08,
        "chartlet-flow-label" => 13.0,
        "chartlet-seq-guard" | "chartlet-seq-tag" => 10.0,
        "chartlet-flow-card" | "chartlet-flow-sublabel" | "chartlet-flow-group-label" => 11.0,
        _ => 12.0,
    }
}

/// Every text with its box.
fn texts(scene: &Scene) -> Vec<(&'static str, String, Area)> {
    scene
        .elements
        .iter()
        .filter_map(|element| match element {
            Element::Text(text) => {
                let size = size(text.class);
                let width = BuiltinMetrics.width(&text.content, size);
                let left = match text.anchor {
                    TextAnchor::Start => text.x,
                    TextAnchor::Middle => text.x - width / 2.0,
                    TextAnchor::End => text.x - width,
                };
                let area = (left, text.y - 0.7 * size, left + width, text.y + 0.2 * size);
                Some((text.class, text.content.clone(), area))
            }
            _ => None,
        })
        .collect()
}

/// The box of every shape, with its class.
fn shapes(scene: &Scene) -> Vec<(&'static str, Area)> {
    scene
        .elements
        .iter()
        .filter_map(|element| match element {
            Element::Rect(rect) => Some((
                rect.class,
                (rect.x, rect.y, rect.x + rect.width, rect.y + rect.height),
            )),
            Element::Polyline(line) => {
                let xs = || line.points.iter().map(|point| point.0);
                let ys = || line.points.iter().map(|point| point.1);
                Some((
                    line.class,
                    (
                        xs().fold(f64::INFINITY, f64::min),
                        ys().fold(f64::INFINITY, f64::min),
                        xs().fold(f64::NEG_INFINITY, f64::max),
                        ys().fold(f64::NEG_INFINITY, f64::max),
                    ),
                ))
            }
            _ => None,
        })
        .collect()
}

fn overlap(a: Area, b: Area) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

fn assert_on_canvas(scene: &Scene) {
    let (width, height) = (f64::from(scene.width), f64::from(scene.height));
    let texts = texts(scene).into_iter().map(|(_, text, area)| (text, area));
    let shapes = shapes(scene)
        .into_iter()
        .map(|(class, area)| (class.to_owned(), area));
    for (what, area) in texts.chain(shapes) {
        assert!(
            area.0 >= -0.5 && area.1 >= -0.5 && area.2 <= width + 0.5 && area.3 <= height + 0.5,
            "{what} at {area:?} leaves the canvas of {width} x {height}"
        );
    }
}

fn assert_no_text_under_a_box(scene: &Scene, class: &str) {
    let found: Vec<_> = texts(scene)
        .into_iter()
        .filter(|(of, _, _)| *of == class)
        .collect();
    assert!(!found.is_empty(), "no {class}");
    for (_, text, area) in found {
        assert!(
            shapes(scene)
                .iter()
                .all(|(class, other)| !class.starts_with("chartlet-flow-node")
                    || !overlap(area, *other)),
            "{text} lies under a box"
        );
    }
}

fn assert_texts_apart(scene: &Scene) {
    let texts = texts(scene);
    for (index, (_, a, area)) in texts.iter().enumerate() {
        for (_, b, other) in &texts[index + 1..] {
            assert!(!overlap(*area, *other), "{a} is drawn over {b}");
        }
    }
}

#[test]
fn steps_of_a_lane_stand_side_by_side_however_the_specification_orders_them() {
    let spec = r#"{"schemaVersion": 1, "type": "flow", "title": "Demo", "flow": {
        "orientation": "portrait",
        "lanes": [{"id": "finance", "label": "Finance"}, {"id": "warehouse", "label": "Warehouse"}],
        "nodes": [
            {"id": "order", "label": "Order received", "lane": "finance"},
            {"id": "pick", "label": "Pick goods", "lane": "warehouse"},
            {"id": "invoice", "label": "Write invoice", "lane": "finance"},
            {"id": "label", "label": "Print label", "lane": "warehouse"}
        ],
        "edges": [{"from": "order", "to": "pick"}, {"from": "order", "to": "invoice"}, {"from": "order", "to": "label"}]}}"#;
    let start = spec.find(r#""edges""#).unwrap();
    let unconnected = format!(r#"{}"edges": []}}}}"#, &spec[..start]);
    for spec in [spec, &unconnected] {
        for orientation in ["portrait", "landscape"] {
            let (scene, warnings) = scene(&spec.replace("portrait", orientation));
            assert!(warnings.is_empty(), "{warnings:?}");
            assert_texts_apart(&scene);
            assert_on_canvas(&scene);
        }
    }
}

#[test]
fn a_lane_without_steps_keeps_the_strip_with_its_name() {
    let (scene, warnings) = scene(
        r#"{"schemaVersion": 1, "type": "flow", "title": "Demo", "flow": {
            "orientation": "landscape",
            "lanes": [{"id": "a", "label": "Sales"}, {"id": "b", "label": "Support"}, {"id": "c", "label": "Stock"}],
            "nodes": [{"id": "n", "label": "Sell", "lane": "a"}]}}"#,
    );
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_on_canvas(&scene);
    assert_texts_apart(&scene);
}

#[test]
fn the_canvas_holds_steps_that_straightening_moved_outwards() {
    let (scene, _) = scene(
        r#"{"schemaVersion": 1, "type": "classes", "title": "Demo", "classes": {
            "orientation": "landscape",
            "classes": [
                {"id": "a", "label": "Customer account"},
                {"id": "b", "label": "Order", "attributes": ["+ id: Int", "+ total: Money"]},
                {"id": "c", "label": "Invoice"}
            ],
            "relations": [{"from": "a", "to": "b"}, {"from": "b", "to": "c"}, {"from": "c", "to": "a"}]}}"#,
    );
    assert_on_canvas(&scene);
}

#[test]
fn the_canvas_holds_a_frame_that_its_name_makes_wider_than_the_last_layer() {
    let spec = r#"{"schemaVersion": 1, "type": "architecture", "title": "Demo", "width": 800, "height": 400,
        "architecture": {"orientation": "landscape",
        "components": [
            {"id": "n0", "label": "Invoice stock"}, {"id": "n1", "label": "Customer"},
            {"id": "n2", "label": "Approve", "in": "b1"}, {"id": "n3", "label": "Archive", "in": "b0"}
        ],
        "connections": [
            {"from": "n0", "to": "n1", "label": "Notify payment", "technology": "gRPC"}, {"from": "n1", "to": "n3"}
        ],
        "boundaries": [
            {"id": "b1", "label": "Zone Reject audit log"}, {"id": "b0", "label": "Zone Rechnungsfreigabe session"}
        ]}}"#;
    let (wide, warnings) = scene(spec);
    assert_on_canvas(&wide);
    assert!(warnings.is_empty(), "{warnings:?}");
    let (narrow, warnings) = scene(&spec.replace("800", "400"));
    assert_on_canvas(&narrow);
    assert_eq!(
        (warnings[0].code, warnings[0].path.as_str()),
        ("canvas_too_small", "/width")
    );
}

#[test]
fn cardinalities_stand_clear_of_the_boxes_and_of_each_other() {
    let spec = r#"{"schemaVersion": 1, "type": "classes", "title": "Demo", "classes": {
        "orientation": "landscape", "spacing": "normal",
        "classes": [
            {"id": "a", "label": "Order", "attributes": ["+ id: Int"]},
            {"id": "b", "label": "Customer", "attributes": ["+ id: Int"]}
        ],
        "relations": [{"from": "a", "to": "b", "label": "belongs to", "fromCardinality": "0..*", "toCardinality": "1..*"}]}}"#;
    for spec in [spec, &spec.replace(r#""label": "belongs to", "#, "")] {
        for orientation in ["landscape", "portrait"] {
            for spacing in ["normal", "compact"] {
                let spec = spec
                    .replace("landscape", orientation)
                    .replace("normal", spacing);
                let (scene, warnings) = scene(&spec);
                assert!(warnings.is_empty(), "{warnings:?}");
                assert_no_text_under_a_box(&scene, "chartlet-flow-card");
                assert_texts_apart(&scene);
            }
        }
    }
}

#[test]
fn cardinalities_stand_clear_of_the_label_of_their_relation() {
    let (scene, warnings) = scene(include_str!("../../examples/invoice-model.json"));
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_no_text_under_a_box(&scene, "chartlet-flow-card");
    assert_texts_apart(&scene);
}

#[test]
fn the_signs_of_a_delta_stand_clear_of_the_type_tags() {
    let spec = include_str!("../../examples/orders-delta.json").replacen(
        r#""type""#,
        r#""look": "editorial", "type""#,
        1,
    );
    let (scene, _) = scene(&spec);
    // The sign on the corner may touch the edge of a plate, but not the letters inside.
    let tags: Vec<Area> = shapes(&scene)
        .into_iter()
        .filter(|(class, _)| *class == "chartlet-diagram-tag")
        .map(|(_, area)| (area.0 + 3.0, area.1, area.2 - 3.0, area.3))
        .collect();
    assert!(tags.len() > 1);
    for element in &scene.elements {
        if let Element::Circle(sign) = element
            && sign.class == "chartlet-diagram-badge"
        {
            let (x, y, radius) = (sign.cx, sign.cy, sign.radius);
            let area = (x - radius, y - radius, x + radius, y + radius);
            assert!(tags.iter().all(|tag| !overlap(area, *tag)), "{area:?}");
        }
    }
}

#[test]
fn a_link_of_a_landscape_tree_stands_clear_of_its_node() {
    let (scene, _) = scene(
        r#"{"schemaVersion": 1, "type": "tree", "title": "Demo", "tree": {
            "orientation": "landscape",
            "nodes": [
                {"id": "a", "label": "Holding"},
                {"id": "b", "label": "Retail", "parent": "a", "link": "Anteil 51 %"},
                {"id": "c", "label": "Digital", "parent": "a", "link": "Stimmrechtsanteil 49 %"}
            ]}}"#,
    );
    assert_no_text_under_a_box(&scene, "chartlet-diagram-chip-text");
    assert_on_canvas(&scene);
}

#[test]
fn the_before_panel_of_a_delta_shows_the_component_as_it_was() {
    const NEW: &str = r#""label": "Payments", "sublabel": "PostgreSQL""#;
    let spec = r#"{"schemaVersion": 1, "type": "architecture", "title": "Demo", "width": 1000, "locale": "de", "architecture": {
        "components": [
            {"id": "web", "label": "Web shop"}, {"id": "old", "label": "Billing"},
            {"id": "new", "label": "Payments", "sublabel": "PostgreSQL", "kind": "database", "replaces": "old"}
        ],
        "connections": [{"from": "web", "to": "old", "label": "charges"}, {"from": "web", "to": "new", "label": "charges"}],
        "views": [
            {"key": "a", "title": "Today", "components": ["web", "old"]},
            {"key": "b", "title": "Target", "components": ["web", "new"]}
        ],
        "delta": {"before": "a", "after": "b"}}}"#;
    let long = spec
        .replace(NEW, r#""label": "Payment processing platform cluster""#)
        .replace(
            r#""label": "Billing""#,
            r#""label": "Billing", "sublabel": "COBOL""#,
        );
    for (spec, old) in [
        (spec, vec!["Web shop", "Billing"]),
        (&long, vec!["Web shop", "Billing", "COBOL"]),
    ] {
        let (scene, _) = scene(spec);
        // The panels stand side by side.
        let middle = f64::from(scene.width) / 2.0;
        let before: Vec<String> = texts(&scene)
            .into_iter()
            .filter(|(class, _, area)| class.starts_with("chartlet-flow") && area.0 < middle)
            .map(|(_, text, _)| text)
            .collect();
        assert_eq!(before, old);
        // A service before, a database after.
        let mut stores = shapes(&scene)
            .into_iter()
            .filter(|(class, _)| class.contains("role-teal") || class.contains("rim"))
            .peekable();
        assert!(stores.peek().is_some());
        assert!(stores.all(|(_, area)| area.0 > middle));
        // The signs speak the language of the diagram.
        assert!(scene.elements.iter().any(|element| matches!(
            element,
            Element::Circle(circle) if circle.tooltip.as_deref() == Some("geändert")
        )));
    }
}
