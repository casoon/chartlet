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
    } else if spec.venn.is_some() {
        crate::venn::layout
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
fn a_long_column_label_of_a_board_ends_before_the_count() {
    let spec = include_str!("../../examples/sprint-board.json").replace(
        r#""Backlog""#,
        r#""Backlog Bundesverwaltungsangelegenheiten""#,
    );
    let (scene, warnings) = scene(&spec);
    assert!(
        warnings
            .iter()
            .any(|warning| warning.path == "/kanban/columns/0/label"),
        "{warnings:?}"
    );
    assert_texts_apart(&scene);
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

#[test]
fn flows_back_stay_on_the_canvas_of_a_sankey_diagram() {
    for size in [
        r#""width": 200, "height": 520"#,
        r#""width": 320, "height": 520"#,
        r#""width": 1200, "height": 630"#,
        r#""width": 2400, "height": 1600"#,
    ] {
        let (scene, _) = scene(
            &r#"{"schemaVersion": 1, "type": "sankey", "title": "Demo", SIZE, "sankey": {"links": [
                {"from": "Intake", "to": "Plant", "value": 60},
                {"from": "Plant", "to": "Users", "value": 100},
                {"from": "Users", "to": "Plant", "value": 40, "back": true},
                {"from": "Users", "to": "Intake", "value": 20, "back": true}
            ]}}"#
                .replace("SIZE", size),
        );
        assert_on_canvas(&scene);
    }
}

#[test]
fn a_shortened_sankey_label_names_the_node_in_the_specification() {
    let spec = r#"{"schemaVersion": 1, "type": "sankey", "title": "Demo", "width": 300, "sankey": {"links": [
        {"from": "A source with a long name", "to": "A first use with a long name", "value": 10},
        {"from": "A source with a long name", "to": "A second use with a long name", "value": 50}
    ]}}"#;
    let paths = |spec: &str| -> Vec<String> {
        let (_, warnings) = scene(spec);
        warnings
            .into_iter()
            .map(|warning| format!("{} {}", warning.code, warning.path))
            .collect()
    };
    let shortened = |path: &str| format!("text_truncated {path}");
    let by_links = paths(spec);
    for path in [
        "/sankey/links/0/from",
        "/sankey/links/0/to",
        "/sankey/links/1/to",
    ] {
        assert!(by_links.contains(&shortened(path)), "{by_links:?}");
    }
    let listed = paths(&spec.replace(
        r#""links""#,
        r#""nodes": [{"label": "A second use with a long name"}], "links""#,
    ));
    assert!(
        listed.contains(&shortened("/sankey/nodes/0/label")),
        "{listed:?}"
    );
}

#[test]
fn the_legend_of_the_phases_of_a_plan_wraps() {
    let (scene, _) = scene(
        r#"{"schemaVersion": 1, "type": "plan", "title": "Demo", "width": 360, "height": 360, "plan": {"areas": [
            {"id": "a", "label": "Office", "x": 0, "y": 0, "w": 4, "h": 4, "phase": "Existing building"},
            {"id": "b", "label": "Lab", "x": 4, "y": 0, "w": 4, "h": 4, "phase": "Construction phase 1"},
            {"id": "c", "label": "Yard", "x": 8, "y": 0, "w": 3, "h": 4, "phase": "Construction phase 2"}
        ]}}"#,
    );
    assert_on_canvas(&scene);
    assert_texts_apart(&scene);
}

#[test]
fn a_low_value_map_grows_and_says_so() {
    let (scene, warnings) = scene(
        r#"{"schemaVersion": 1, "type": "valuemap", "title": "Demo", "height": 160, "locale": "de", "valuemap": {"components": [
            {"id": "a", "label": "Shop", "visibility": 0.9, "evolution": 0.5, "movesTo": {"evolution": 0.7}},
            {"id": "b", "label": "Hosting", "visibility": 0.1, "evolution": 0.9}
        ]}}"#,
    );
    assert_on_canvas(&scene);
    assert!(
        warnings
            .iter()
            .any(|warning| (warning.code, warning.path.as_str()) == ("canvas_too_small", "/height")),
        "{warnings:?}"
    );
    let tooltips: Vec<&str> = scene
        .elements
        .iter()
        .filter_map(|element| match element {
            Element::Circle(circle) => circle.tooltip.as_deref(),
            _ => None,
        })
        .collect();
    assert_eq!(
        tooltips,
        [
            "Shop: bewegt sich zu 70\u{202f}%",
            "Shop: Sichtbarkeit 90\u{202f}%, Entwicklung 50\u{202f}%",
            "Hosting: Sichtbarkeit 10\u{202f}%, Entwicklung 90\u{202f}%"
        ]
    );
}

#[test]
fn fragments_that_begin_together_keep_their_conditions_apart() {
    let (scene, warnings) = scene(
        r#"{"schemaVersion": 1, "type": "sequence", "title": "Demo", "sequence": {
            "orientation": "landscape",
            "participants": [{"id": "a", "label": "Client"}, {"id": "b", "label": "Server"}],
            "messages": [
                {"from": "a", "to": "b", "label": "request"},
                {"from": "b", "to": "a", "label": "response", "kind": "reply"},
                {"from": "a", "to": "b", "label": "log"},
                {"from": "a", "to": "b", "label": "retry"}
            ],
            "fragments": [
                {"kind": "alt", "label": "cache is cold", "from": 0, "to": 3,
                 "else": [{"from": 2, "label": "cache is warm enough"}]},
                {"kind": "loop", "label": "until ready", "from": 0, "to": 1},
                {"kind": "opt", "label": "with tracing", "from": 2, "to": 3}
            ]}}"#,
    );
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_texts_apart(&scene);
}

#[test]
fn the_mobile_variant_alone_names_its_own_size() {
    let options = RenderOptions {
        variant: Variant::Mobile,
        ..RenderOptions::default()
    };
    let output = render_json(
        r#"{"schemaVersion": 1, "type": "flow", "title": "Demo", "mobile": {"width": 200, "height": 160}, "flow": {
            "nodes": [
                {"id": "a", "label": "A long step name here"}, {"id": "b", "label": "Another long step name"},
                {"id": "c", "label": "Third long step name"}
            ],
            "edges": [{"from": "a", "to": "b"}, {"from": "a", "to": "c"}]}}"#,
        RenderFormat::Svg,
        &options,
    )
    .unwrap();
    let width = output
        .warnings
        .iter()
        .find(|warning| warning.path == "/mobile/width")
        .expect("the canvas is too narrow");
    assert_eq!(width.code, "canvas_too_small");
    assert!(
        width.message.contains("raise mobile.width to"),
        "{}",
        width.message
    );
}

#[test]
fn a_column_over_its_limit_says_so_in_the_language_of_the_board() {
    let output = render_ok(
        r#"{"schemaVersion": 1, "type": "kanban", "title": "Demo", "locale": "de", "kanban": {"columns": [
            {"label": "Offen", "limit": 1, "cards": [{"title": "Eins"}, {"title": "Zwei"}]},
            {"label": "Fertig", "cards": []}
        ]}}"#,
    );
    assert!(
        output
            .content
            .contains("<title>Offen: über der Grenze</title>")
    );
}

#[test]
fn every_technology_in_an_editorial_comparison_stands_on_its_plate() {
    let spec = include_str!("../../examples/orders-delta.json").replacen(
        r#""type""#,
        r#""look": "editorial", "type""#,
        1,
    );
    let (scene, _) = scene(&spec);
    let plates: Vec<Area> = shapes(&scene)
        .into_iter()
        .filter(|(class, _)| *class == "chartlet-diagram-chip")
        .map(|(_, area)| area)
        .collect();
    let mut technologies = 0;
    for element in &scene.elements {
        if let Element::Text(text) = element
            && text.class == "chartlet-diagram-tech"
        {
            technologies += 1;
            assert!(
                plates.iter().any(|plate| plate.0 <= text.x
                    && text.x <= plate.2
                    && plate.1 <= text.y
                    && text.y <= plate.3),
                "{} at {}, {} has no plate",
                text.content,
                text.x,
                text.y
            );
        }
    }
    assert!(technologies > 0);
}

#[test]
fn long_labels_of_a_venn_diagram_stay_apart() {
    let long = "component libraries, design systems and their handover";
    for width in [360, 480, 600, 760, 1000] {
        let spec = format!(
            r#"{{"schemaVersion": 1, "type": "venn", "title": "Skills", "width": {width}, "height": 520,
                "venn": {{"sets": ["Design and research", "Engineering", "Operations"], "regions": [
                {{"sets": ["Design and research"], "label": "Only {long}", "count": 3}},
                {{"sets": ["Engineering"], "label": "Engineering {long}", "count": 9}},
                {{"sets": ["Operations"], "label": "Operating {long}", "count": 2}},
                {{"sets": ["Design and research", "Engineering"], "label": "Prototyping {long}", "count": 4}},
                {{"sets": ["Design and research", "Operations"], "label": "Testing {long}", "count": 2}},
                {{"sets": ["Engineering", "Operations"], "label": "Analytics {long}", "count": 3}}]}}}}"#
        );
        let (scene, _) = scene(&spec);
        assert_texts_apart(&scene);
        // Circles that a gutter would squeeze get a key instead.
        let radius = scene
            .elements
            .iter()
            .find_map(|element| match element {
                Element::Circle(circle) if circle.class.starts_with("chartlet-venn ") => {
                    Some(circle.radius)
                }
                _ => None,
            })
            .unwrap();
        assert!(radius >= 64.0, "{width}: {radius}");
    }
}

#[test]
fn the_labels_of_a_plan_with_all_rooms_on_one_side_stay_on_the_canvas() {
    let rooms: Vec<String> = (0..12)
        .map(|index| {
            format!(
                r#"{{"id": "r{index}", "label": "Room {index}", "x": {}, "y": {}, "w": 1, "h": 1, "phase": "Now"}}"#,
                index % 3,
                9 + index / 3
            )
        })
        .collect();
    let (scene, _) = scene(&format!(
        r#"{{"schemaVersion": 1, "type": "plan", "title": "P", "width": 900, "height": 320, "plan": {{
            "areas": [{{"id": "site", "label": "Site", "kind": "outdoor", "x": 0, "y": 0, "w": 13, "h": 13}}, {}]}}}}"#,
        rooms.join(", ")
    ));
    assert_texts_apart(&scene);
    for element in &scene.elements {
        if let Element::Text(text) = element {
            assert!(text.y + 3.0 <= f64::from(scene.height), "{}", text.content);
        }
    }
}

#[test]
fn no_leader_line_of_a_venn_diagram_runs_through_a_text() {
    let long = "Prototyping, design systems, component libraries and handover";
    let three = include_str!("../../examples/team-skills.json").replace("Prototyping", long);
    let two = format!(
        r#"{{"schemaVersion": 1, "type": "venn", "title": "Overlap", "width": 600, "height": 360,
            "venn": {{"sets": ["A", "B"], "regions": [{{"sets": ["A"], "label": "Left", "count": 1}},
            {{"sets": ["B"], "label": "Right", "count": 2}},
            {{"sets": ["A", "B"], "label": "{long}", "count": 3}}]}}}}"#
    );
    for spec in [three, two] {
        let (scene, _) = scene(&spec);
        let texts = texts(&scene);
        let mut leaders = 0;
        for element in &scene.elements {
            if let Element::Line(line) = element
                && line.class == "chartlet-venn-leader"
            {
                leaders += 1;
                for step in 0..=100 {
                    let part = f64::from(step) / 100.0;
                    let (x, y) = (
                        line.x1 + part * (line.x2 - line.x1),
                        line.y1 + part * (line.y2 - line.y1),
                    );
                    for (_, text, area) in &texts {
                        assert!(
                            x < area.0 || x > area.2 || y < area.1 || y > area.3,
                            "a leader runs through {text}"
                        );
                    }
                }
            }
        }
        assert!(leaders > 0);
    }
}
