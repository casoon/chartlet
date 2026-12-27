//! Forced colors, such as the contrast themes of Windows: the custom properties become system
//! colors, and no property a stylesheet reads is forgotten.

use super::render_ok;
use crate::{RenderFormat, RenderOptions, Styles, Variant, render_json, stylesheet};

const RULE: &str = "@media (forced-colors:active){.chartlet-root{";

const DECLARED: &str = r##"{"schemaVersion":1,"type":"time","title":"Orders","panes":[{"layers":[
    {"mark":"line","name":"Orders","color":"#123456",
     "points":[{"time":"2026-01-01","value":1},{"time":"2026-01-02","value":2}]}]}]}"##;

/// The names of the custom properties `css` reads.
fn read(css: &str) -> std::collections::BTreeSet<&str> {
    css.split("var(--chartlet-")
        .skip(1)
        .filter_map(|rest| rest.split([')', ',']).next())
        .collect()
}

#[test]
fn every_property_of_the_stylesheet_has_a_forced_color() {
    let sheet = stylesheet();
    let start = sheet.find(RULE).expect("the rule") + RULE.len();
    let rule = &sheet[start..start + sheet[start..].find('}').expect("its end")];
    for name in read(&sheet) {
        // The scales keep their colors: their cells bring their own text colors.
        if name.starts_with("diverging-") || name.starts_with("heat-") {
            continue;
        }
        assert!(rule.contains(&format!("--chartlet-{name}:")), "{name}");
    }
    assert_eq!(sheet.matches(RULE).count(), 1);
}

#[test]
fn a_chart_forces_the_properties_it_reads_and_no_others() {
    let svg = render_ok(
        r##"{"schemaVersion":1,"type":"bar","title":"T","tokens":{"text":"#111111"},
            "data":[{"label":"A","value":1}]}"##,
    )
    .content;
    let rule = &svg[svg.find(RULE).expect("the rule")..svg.find("</style>").expect("a style")];
    assert!(rule.contains("--chartlet-text:CanvasText!important"));
    assert!(rule.contains("--chartlet-background:Canvas!important"));
    assert!(!rule.contains("--chartlet-role-"));
}

#[test]
fn a_declared_layer_color_is_mixed_with_the_text_color() {
    let mixed = "stroke:color-mix(in srgb,#123456,CanvasText)";
    for styles in [Styles::Inline, Styles::External] {
        let options = RenderOptions {
            styles,
            ..RenderOptions::default()
        };
        let svg = render_json(DECLARED, RenderFormat::Svg, &options).expect("renders");
        assert!(svg.content.contains(mixed), "{styles:?}");
    }
}

#[test]
fn the_print_variant_has_no_forced_colors() {
    let options = RenderOptions {
        variant: Variant::Print,
        ..RenderOptions::default()
    };
    let svg = render_json(DECLARED, RenderFormat::Svg, &options).expect("renders");
    assert!(!svg.content.contains("forced-colors"));
}
