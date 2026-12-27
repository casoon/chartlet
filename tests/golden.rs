use chartlet::{ChartSpec, RenderFormat, RenderOptions, Variant, render_json};

mod report;

/// Every example as name, specification and reviewed SVG.
const EXAMPLES: &[(&str, &str, &str)] = &[
    (
        "monthly-revenue",
        include_str!("../examples/monthly-revenue.json"),
        include_str!("../examples/monthly-revenue.svg"),
    ),
    (
        "quarterly-change",
        include_str!("../examples/quarterly-change.json"),
        include_str!("../examples/quarterly-change.svg"),
    ),
    (
        "budget-vs-actual",
        include_str!("../examples/budget-vs-actual.json"),
        include_str!("../examples/budget-vs-actual.svg"),
    ),
    (
        "monthly-trend",
        include_str!("../examples/monthly-trend.json"),
        include_str!("../examples/monthly-trend.svg"),
    ),
    (
        "operating-costs",
        include_str!("../examples/operating-costs.json"),
        include_str!("../examples/operating-costs.svg"),
    ),
    (
        "support-volume",
        include_str!("../examples/support-volume.json"),
        include_str!("../examples/support-volume.svg"),
    ),
    (
        "revenue-by-channel",
        include_str!("../examples/revenue-by-channel.json"),
        include_str!("../examples/revenue-by-channel.svg"),
    ),
    (
        "signup-conversion",
        include_str!("../examples/signup-conversion.json"),
        include_str!("../examples/signup-conversion.svg"),
    ),
    (
        "headcount",
        include_str!("../examples/headcount.json"),
        include_str!("../examples/headcount.svg"),
    ),
    (
        "csat-by-region",
        include_str!("../examples/csat-by-region.json"),
        include_str!("../examples/csat-by-region.svg"),
    ),
    (
        "daily-orders",
        include_str!("../examples/daily-orders.json"),
        include_str!("../examples/daily-orders.svg"),
    ),
    (
        "revenue-vs-forecast",
        include_str!("../examples/revenue-vs-forecast.json"),
        include_str!("../examples/revenue-vs-forecast.svg"),
    ),
    (
        "temperature-projection",
        include_str!("../examples/temperature-projection.json"),
        include_str!("../examples/temperature-projection.svg"),
    ),
    (
        "annual-mean-threshold",
        include_str!("../examples/annual-mean-threshold.json"),
        include_str!("../examples/annual-mean-threshold.svg"),
    ),
    (
        "warming-stripes",
        include_str!("../examples/warming-stripes.json"),
        include_str!("../examples/warming-stripes.svg"),
    ),
    (
        "daily-anomaly-calendar",
        include_str!("../examples/daily-anomaly-calendar.json"),
        include_str!("../examples/daily-anomaly-calendar.svg"),
    ),
    (
        "warming-contributions",
        include_str!("../examples/warming-contributions.json"),
        include_str!("../examples/warming-contributions.svg"),
    ),
    (
        "emission-pathways",
        include_str!("../examples/emission-pathways.json"),
        include_str!("../examples/emission-pathways.svg"),
    ),
    (
        "sensor-readings",
        include_str!("../examples/sensor-readings.json"),
        include_str!("../examples/sensor-readings.svg"),
    ),
    (
        "release-incidents",
        include_str!("../examples/release-incidents.json"),
        include_str!("../examples/release-incidents.svg"),
    ),
    (
        "share-price",
        include_str!("../examples/share-price.json"),
        include_str!("../examples/share-price.svg"),
    ),
    (
        "candle-soft",
        include_str!("../examples/candle-soft.json"),
        include_str!("../examples/candle-soft.svg"),
    ),
    (
        "candle-solid",
        include_str!("../examples/candle-solid.json"),
        include_str!("../examples/candle-solid.svg"),
    ),
    (
        "candle-zones",
        include_str!("../examples/candle-zones.json"),
        include_str!("../examples/candle-zones.svg"),
    ),
    (
        "label-places",
        include_str!("../examples/label-places.json"),
        include_str!("../examples/label-places.svg"),
    ),
    (
        "sparkline-candles",
        include_str!("../examples/sparkline-candles.json"),
        include_str!("../examples/sparkline-candles.svg"),
    ),
    (
        "volume-columns",
        include_str!("../examples/volume-columns.json"),
        include_str!("../examples/volume-columns.svg"),
    ),
    (
        "candle-anatomy",
        include_str!("../examples/candle-anatomy.json"),
        include_str!("../examples/candle-anatomy.svg"),
    ),
    (
        "dense-candles",
        include_str!("../examples/dense-candles.json"),
        include_str!("../examples/dense-candles.svg"),
    ),
    (
        "candle-panes",
        include_str!("../examples/candle-panes.json"),
        include_str!("../examples/candle-panes.svg"),
    ),
    (
        "wave-count",
        include_str!("../examples/wave-count.json"),
        include_str!("../examples/wave-count.svg"),
    ),
    (
        "point-figure-count",
        include_str!("../examples/point-figure-count.json"),
        include_str!("../examples/point-figure-count.svg"),
    ),
    (
        "stepped-labels",
        include_str!("../examples/stepped-labels.json"),
        include_str!("../examples/stepped-labels.svg"),
    ),
    (
        "mobile-revenue",
        include_str!("../examples/mobile-revenue.json"),
        include_str!("../examples/mobile-revenue.svg"),
    ),
    (
        "cache-lookup",
        include_str!("../examples/cache-lookup.json"),
        include_str!("../examples/cache-lookup.svg"),
    ),
    (
        "async-export",
        include_str!("../examples/async-export.json"),
        include_str!("../examples/async-export.svg"),
    ),
    (
        "release-flow",
        include_str!("../examples/release-flow.json"),
        include_str!("../examples/release-flow.svg"),
    ),
    (
        "order-flow",
        include_str!("../examples/order-flow.json"),
        include_str!("../examples/order-flow.svg"),
    ),
    (
        "ticket-states",
        include_str!("../examples/ticket-states.json"),
        include_str!("../examples/ticket-states.svg"),
    ),
    (
        "shop-architecture",
        include_str!("../examples/shop-architecture.json"),
        include_str!("../examples/shop-architecture.svg"),
    ),
    (
        "shop-symbols",
        include_str!("../examples/shop-symbols.json"),
        include_str!("../examples/shop-symbols.svg"),
    ),
    (
        "booking-context",
        include_str!("../examples/booking-context.json"),
        include_str!("../examples/booking-context.svg"),
    ),
    (
        "booking-containers",
        include_str!("../examples/booking-containers.json"),
        include_str!("../examples/booking-containers.svg"),
    ),
    (
        "booking-deployment",
        include_str!("../examples/booking-deployment.json"),
        include_str!("../examples/booking-deployment.svg"),
    ),
    (
        "billing-migration",
        include_str!("../examples/billing-migration.json"),
        include_str!("../examples/billing-migration.svg"),
    ),
    (
        "payment-redesign",
        include_str!("../examples/payment-redesign.json"),
        include_str!("../examples/payment-redesign.svg"),
    ),
    (
        "checkout-calls",
        include_str!("../examples/checkout-calls.json"),
        include_str!("../examples/checkout-calls.svg"),
    ),
    (
        "shop-deployment",
        include_str!("../examples/shop-deployment.json"),
        include_str!("../examples/shop-deployment.svg"),
    ),
    (
        "request-volume",
        include_str!("../examples/request-volume.json"),
        include_str!("../examples/request-volume.svg"),
    ),
    (
        "contract-review",
        include_str!("../examples/contract-review.json"),
        include_str!("../examples/contract-review.svg"),
    ),
    (
        "invoice-model",
        include_str!("../examples/invoice-model.json"),
        include_str!("../examples/invoice-model.svg"),
    ),
    (
        "co-authors",
        include_str!("../examples/co-authors.json"),
        include_str!("../examples/co-authors.svg"),
    ),
    (
        "service-dependencies",
        include_str!("../examples/service-dependencies.json"),
        include_str!("../examples/service-dependencies.svg"),
    ),
    (
        "improvement-cycle",
        include_str!("../examples/improvement-cycle.json"),
        include_str!("../examples/improvement-cycle.svg"),
    ),
    (
        "growth-flywheel",
        include_str!("../examples/growth-flywheel.json"),
        include_str!("../examples/growth-flywheel.svg"),
    ),
    (
        "department-budgets",
        include_str!("../examples/department-budgets.json"),
        include_str!("../examples/department-budgets.svg"),
    ),
    (
        "claim-handling",
        include_str!("../examples/claim-handling.json"),
        include_str!("../examples/claim-handling.svg"),
    ),
    (
        "climate-similarity",
        include_str!("../examples/climate-similarity.json"),
        include_str!("../examples/climate-similarity.svg"),
    ),
    (
        "service-fan-out",
        include_str!("../examples/service-fan-out.json"),
        include_str!("../examples/service-fan-out.svg"),
    ),
    (
        "order-fulfilment",
        include_str!("../examples/order-fulfilment.json"),
        include_str!("../examples/order-fulfilment.svg"),
    ),
    (
        "payment-interfaces",
        include_str!("../examples/payment-interfaces.json"),
        include_str!("../examples/payment-interfaces.svg"),
    ),
    (
        "tenant-architecture",
        include_str!("../examples/tenant-architecture.json"),
        include_str!("../examples/tenant-architecture.svg"),
    ),
    (
        "sign-in-sequence",
        include_str!("../examples/sign-in-sequence.json"),
        include_str!("../examples/sign-in-sequence.svg"),
    ),
    (
        "ownership-structure",
        include_str!("../examples/ownership-structure.json"),
        include_str!("../examples/ownership-structure.svg"),
    ),
    (
        "family-tree",
        include_str!("../examples/family-tree.json"),
        include_str!("../examples/family-tree.svg"),
    ),
    (
        "product-strategy",
        include_str!("../examples/product-strategy.json"),
        include_str!("../examples/product-strategy.svg"),
    ),
    (
        "framework-benchmarks",
        include_str!("../examples/framework-benchmarks.json"),
        include_str!("../examples/framework-benchmarks.svg"),
    ),
    (
        "benefit-and-harm",
        include_str!("../examples/benefit-and-harm.json"),
        include_str!("../examples/benefit-and-harm.svg"),
    ),
    (
        "response-times",
        include_str!("../examples/response-times.json"),
        include_str!("../examples/response-times.svg"),
    ),
    (
        "satisfaction-scores",
        include_str!("../examples/satisfaction-scores.json"),
        include_str!("../examples/satisfaction-scores.svg"),
    ),
    (
        "trial-effects",
        include_str!("../examples/trial-effects.json"),
        include_str!("../examples/trial-effects.svg"),
    ),
    (
        "product-roadmap",
        include_str!("../examples/product-roadmap.json"),
        include_str!("../examples/product-roadmap.svg"),
    ),
    (
        "revenue-to-profit",
        include_str!("../examples/revenue-to-profit.json"),
        include_str!("../examples/revenue-to-profit.svg"),
    ),
    (
        "energy-sources",
        include_str!("../examples/energy-sources.json"),
        include_str!("../examples/energy-sources.svg"),
    ),
    (
        "weekly-response",
        include_str!("../examples/weekly-response.json"),
        include_str!("../examples/weekly-response.svg"),
    ),
    (
        "permission-matrix",
        include_str!("../examples/permission-matrix.json"),
        include_str!("../examples/permission-matrix.svg"),
    ),
    (
        "regional-slope",
        include_str!("../examples/regional-slope.json"),
        include_str!("../examples/regional-slope.svg"),
    ),
    (
        "support-rank",
        include_str!("../examples/support-rank.json"),
        include_str!("../examples/support-rank.svg"),
    ),
    (
        "checkout-funnel",
        include_str!("../examples/checkout-funnel.json"),
        include_str!("../examples/checkout-funnel.svg"),
    ),
    (
        "support-tiers",
        include_str!("../examples/support-tiers.json"),
        include_str!("../examples/support-tiers.svg"),
    ),
    (
        "framework-profile",
        include_str!("../examples/framework-profile.json"),
        include_str!("../examples/framework-profile.svg"),
    ),
    (
        "monthly-rainfall",
        include_str!("../examples/monthly-rainfall.json"),
        include_str!("../examples/monthly-rainfall.svg"),
    ),
    (
        "wind-directions",
        include_str!("../examples/wind-directions.json"),
        include_str!("../examples/wind-directions.svg"),
    ),
    (
        "market-by-region",
        include_str!("../examples/market-by-region.json"),
        include_str!("../examples/market-by-region.svg"),
    ),
    (
        "product-portfolio",
        include_str!("../examples/product-portfolio.json"),
        include_str!("../examples/product-portfolio.svg"),
    ),
    (
        "election-result",
        include_str!("../examples/election-result.json"),
        include_str!("../examples/election-result.svg"),
    ),
    (
        "budget-by-department",
        include_str!("../examples/budget-by-department.json"),
        include_str!("../examples/budget-by-department.svg"),
    ),
    (
        "energy-flow",
        include_str!("../examples/energy-flow.json"),
        include_str!("../examples/energy-flow.svg"),
    ),
    (
        "response-distribution",
        include_str!("../examples/response-distribution.json"),
        include_str!("../examples/response-distribution.svg"),
    ),
    (
        "overall-survival",
        include_str!("../examples/overall-survival.json"),
        include_str!("../examples/overall-survival.svg"),
    ),
    (
        "gene-expression",
        include_str!("../examples/gene-expression.json"),
        include_str!("../examples/gene-expression.svg"),
    ),
    (
        "allometry",
        include_str!("../examples/allometry.json"),
        include_str!("../examples/allometry.svg"),
    ),
    (
        "genome-scan",
        include_str!("../examples/genome-scan.json"),
        include_str!("../examples/genome-scan.svg"),
    ),
    (
        "feature-priorities",
        include_str!("../examples/feature-priorities.json"),
        include_str!("../examples/feature-priorities.svg"),
    ),
    (
        "latency-by-region",
        include_str!("../examples/latency-by-region.json"),
        include_str!("../examples/latency-by-region.svg"),
    ),
    (
        "order-model",
        include_str!("../examples/order-model.json"),
        include_str!("../examples/order-model.svg"),
    ),
    (
        "water-cycle",
        include_str!("../examples/water-cycle.json"),
        include_str!("../examples/water-cycle.svg"),
    ),
    (
        "shop-schema",
        include_str!("../examples/shop-schema.json"),
        include_str!("../examples/shop-schema.svg"),
    ),
    (
        "shop-modules",
        include_str!("../examples/shop-modules.json"),
        include_str!("../examples/shop-modules.svg"),
    ),
    (
        "subscription-model",
        include_str!("../examples/subscription-model.json"),
        include_str!("../examples/subscription-model.svg"),
    ),
    (
        "satisfaction-by-quarter",
        include_str!("../examples/satisfaction-by-quarter.json"),
        include_str!("../examples/satisfaction-by-quarter.svg"),
    ),
    (
        "voter-movement",
        include_str!("../examples/voter-movement.json"),
        include_str!("../examples/voter-movement.svg"),
    ),
    (
        "budget-by-sector",
        include_str!("../examples/budget-by-sector.json"),
        include_str!("../examples/budget-by-sector.svg"),
    ),
    (
        "monthly-satisfaction",
        include_str!("../examples/monthly-satisfaction.json"),
        include_str!("../examples/monthly-satisfaction.svg"),
    ),
    (
        "study-selection",
        include_str!("../examples/study-selection.json"),
        include_str!("../examples/study-selection.svg"),
    ),
    (
        "court-instances",
        include_str!("../examples/court-instances.json"),
        include_str!("../examples/court-instances.svg"),
    ),
    (
        "data-tier",
        include_str!("../examples/data-tier.json"),
        include_str!("../examples/data-tier.svg"),
    ),
    (
        "shop-views",
        include_str!("../examples/shop-views.json"),
        include_str!("../examples/shop-views.svg"),
    ),
    (
        "service-perspectives",
        include_str!("../examples/service-perspectives.json"),
        include_str!("../examples/service-perspectives.svg"),
    ),
    (
        "api-environments",
        include_str!("../examples/api-environments.json"),
        include_str!("../examples/api-environments.svg"),
    ),
    (
        "acceleration-indicators",
        include_str!("../examples/acceleration-indicators.json"),
        include_str!("../examples/acceleration-indicators.svg"),
    ),
    (
        "audit-outcomes",
        include_str!("../examples/audit-outcomes.json"),
        include_str!("../examples/audit-outcomes.svg"),
    ),
    (
        "deep-sea-isotopes",
        include_str!("../examples/deep-sea-isotopes.json"),
        include_str!("../examples/deep-sea-isotopes.svg"),
    ),
    (
        "energy-mix",
        include_str!("../examples/energy-mix.json"),
        include_str!("../examples/energy-mix.svg"),
    ),
    (
        "generation-mix",
        include_str!("../examples/generation-mix.json"),
        include_str!("../examples/generation-mix.svg"),
    ),
    (
        "population-and-emissions",
        include_str!("../examples/population-and-emissions.json"),
        include_str!("../examples/population-and-emissions.svg"),
    ),
    (
        "quake-frequency",
        include_str!("../examples/quake-frequency.json"),
        include_str!("../examples/quake-frequency.svg"),
    ),
    (
        "resting-heart-rate",
        include_str!("../examples/resting-heart-rate.json"),
        include_str!("../examples/resting-heart-rate.svg"),
    ),
    (
        "soil-animals",
        include_str!("../examples/soil-animals.json"),
        include_str!("../examples/soil-animals.svg"),
    ),
    (
        "ticket-backlog",
        include_str!("../examples/ticket-backlog.json"),
        include_str!("../examples/ticket-backlog.svg"),
    ),
    (
        "visitors-by-channel",
        include_str!("../examples/visitors-by-channel.json"),
        include_str!("../examples/visitors-by-channel.svg"),
    ),
    (
        "warming-causes",
        include_str!("../examples/warming-causes.json"),
        include_str!("../examples/warming-causes.svg"),
    ),
    (
        "payment-notes",
        include_str!("../examples/payment-notes.json"),
        include_str!("../examples/payment-notes.svg"),
    ),
    (
        "brand-typography",
        include_str!("../examples/brand-typography.json"),
        include_str!("../examples/brand-typography.svg"),
    ),
    (
        "delivery-delays",
        include_str!("../examples/delivery-delays.json"),
        include_str!("../examples/delivery-delays.svg"),
    ),
    (
        "satisfaction-change",
        include_str!("../examples/satisfaction-change.json"),
        include_str!("../examples/satisfaction-change.svg"),
    ),
    (
        "sketch-pipeline",
        include_str!("../examples/sketch-pipeline.json"),
        include_str!("../examples/sketch-pipeline.svg"),
    ),
    (
        "response-swarm",
        include_str!("../examples/response-swarm.json"),
        include_str!("../examples/response-swarm.svg"),
    ),
    (
        "response-ridges",
        include_str!("../examples/response-ridges.json"),
        include_str!("../examples/response-ridges.svg"),
    ),
    (
        "topic-streams",
        include_str!("../examples/topic-streams.json"),
        include_str!("../examples/topic-streams.svg"),
    ),
    (
        "team-skills",
        include_str!("../examples/team-skills.json"),
        include_str!("../examples/team-skills.svg"),
    ),
    (
        "sprint-board",
        include_str!("../examples/sprint-board.json"),
        include_str!("../examples/sprint-board.svg"),
    ),
    (
        "shop-story-map",
        include_str!("../examples/shop-story-map.json"),
        include_str!("../examples/shop-story-map.svg"),
    ),
    (
        "customer-support-journey",
        include_str!("../examples/customer-support-journey.json"),
        include_str!("../examples/customer-support-journey.svg"),
    ),
    (
        "support-blueprint",
        include_str!("../examples/support-blueprint.json"),
        include_str!("../examples/support-blueprint.svg"),
    ),
    (
        "coffee-shop-chain",
        include_str!("../examples/coffee-shop-chain.json"),
        include_str!("../examples/coffee-shop-chain.svg"),
    ),
    (
        "platform-layers",
        include_str!("../examples/platform-layers.json"),
        include_str!("../examples/platform-layers.svg"),
    ),
    (
        "scope-nesting",
        include_str!("../examples/scope-nesting.json"),
        include_str!("../examples/scope-nesting.svg"),
    ),
    (
        "platform-exploded",
        include_str!("../examples/platform-exploded.json"),
        include_str!("../examples/platform-exploded.svg"),
    ),
    (
        "office-floor",
        include_str!("../examples/office-floor.json"),
        include_str!("../examples/office-floor.svg"),
    ),
    (
        "campus-site",
        include_str!("../examples/campus-site.json"),
        include_str!("../examples/campus-site.svg"),
    ),
    (
        "orders-delta",
        include_str!("../examples/orders-delta.json"),
        include_str!("../examples/orders-delta.svg"),
    ),
    (
        "editorial-architecture",
        include_str!("../examples/editorial-architecture.json"),
        include_str!("../examples/editorial-architecture.svg"),
    ),
    (
        "editorial-architecture-dark",
        include_str!("../examples/editorial-architecture-dark.json"),
        include_str!("../examples/editorial-architecture-dark.svg"),
    ),
    (
        "editorial-bars",
        include_str!("../examples/editorial-bars.json"),
        include_str!("../examples/editorial-bars.svg"),
    ),
    (
        "editorial-bars-dark",
        include_str!("../examples/editorial-bars-dark.json"),
        include_str!("../examples/editorial-bars-dark.svg"),
    ),
    (
        "editorial-classes",
        include_str!("../examples/editorial-classes.json"),
        include_str!("../examples/editorial-classes.svg"),
    ),
    (
        "editorial-classes-dark",
        include_str!("../examples/editorial-classes-dark.json"),
        include_str!("../examples/editorial-classes-dark.svg"),
    ),
    (
        "editorial-dense-architecture",
        include_str!("../examples/editorial-dense-architecture.json"),
        include_str!("../examples/editorial-dense-architecture.svg"),
    ),
    (
        "editorial-dense-flow",
        include_str!("../examples/editorial-dense-flow.json"),
        include_str!("../examples/editorial-dense-flow.svg"),
    ),
    (
        "editorial-flow",
        include_str!("../examples/editorial-flow.json"),
        include_str!("../examples/editorial-flow.svg"),
    ),
    (
        "support-triage",
        include_str!("../examples/support-triage.json"),
        include_str!("../examples/support-triage.svg"),
    ),
    (
        "editorial-flow-dark",
        include_str!("../examples/editorial-flow-dark.json"),
        include_str!("../examples/editorial-flow-dark.svg"),
    ),
    (
        "editorial-sequence",
        include_str!("../examples/editorial-sequence.json"),
        include_str!("../examples/editorial-sequence.svg"),
    ),
    (
        "editorial-sequence-dark",
        include_str!("../examples/editorial-sequence-dark.json"),
        include_str!("../examples/editorial-sequence-dark.svg"),
    ),
    (
        "editorial-states",
        include_str!("../examples/editorial-states.json"),
        include_str!("../examples/editorial-states.svg"),
    ),
    (
        "editorial-states-dark",
        include_str!("../examples/editorial-states-dark.json"),
        include_str!("../examples/editorial-states-dark.svg"),
    ),
    (
        "editorial-trend",
        include_str!("../examples/editorial-trend.json"),
        include_str!("../examples/editorial-trend.svg"),
    ),
    (
        "release-focus",
        include_str!("../examples/release-focus.json"),
        include_str!("../examples/release-focus.svg"),
    ),
    (
        "sign-in-focus",
        include_str!("../examples/sign-in-focus.json"),
        include_str!("../examples/sign-in-focus.svg"),
    ),
    (
        "shop-focus",
        include_str!("../examples/shop-focus.json"),
        include_str!("../examples/shop-focus.svg"),
    ),
    (
        "ownership-focus",
        include_str!("../examples/ownership-focus.json"),
        include_str!("../examples/ownership-focus.svg"),
    ),
    (
        "dependencies-focus",
        include_str!("../examples/dependencies-focus.json"),
        include_str!("../examples/dependencies-focus.svg"),
    ),
    (
        "manuscript-states",
        include_str!("../examples/manuscript-states.json"),
        include_str!("../examples/manuscript-states.svg"),
    ),
    (
        "checkout-exits",
        include_str!("../examples/checkout-exits.json"),
        include_str!("../examples/checkout-exits.svg"),
    ),
];

/// Examples with a mobile variant, and its reviewed SVG.
const MOBILE_EXAMPLES: &[(&str, &str, &str)] = &[
    (
        "point-figure-count",
        include_str!("../examples/point-figure-count.json"),
        include_str!("../examples/point-figure-count.mobile.svg"),
    ),
    (
        "co-authors",
        include_str!("../examples/co-authors.json"),
        include_str!("../examples/co-authors.mobile.svg"),
    ),
    (
        "improvement-cycle",
        include_str!("../examples/improvement-cycle.json"),
        include_str!("../examples/improvement-cycle.mobile.svg"),
    ),
    (
        "growth-flywheel",
        include_str!("../examples/growth-flywheel.json"),
        include_str!("../examples/growth-flywheel.mobile.svg"),
    ),
    (
        "volume-columns",
        include_str!("../examples/volume-columns.json"),
        include_str!("../examples/volume-columns.mobile.svg"),
    ),
    (
        "mobile-revenue",
        include_str!("../examples/mobile-revenue.json"),
        include_str!("../examples/mobile-revenue.mobile.svg"),
    ),
    (
        "tenant-architecture",
        include_str!("../examples/tenant-architecture.json"),
        include_str!("../examples/tenant-architecture.mobile.svg"),
    ),
    (
        "sign-in-sequence",
        include_str!("../examples/sign-in-sequence.json"),
        include_str!("../examples/sign-in-sequence.mobile.svg"),
    ),
    (
        "ownership-structure",
        include_str!("../examples/ownership-structure.json"),
        include_str!("../examples/ownership-structure.mobile.svg"),
    ),
    (
        "family-tree",
        include_str!("../examples/family-tree.json"),
        include_str!("../examples/family-tree.mobile.svg"),
    ),
    (
        "framework-benchmarks",
        include_str!("../examples/framework-benchmarks.json"),
        include_str!("../examples/framework-benchmarks.mobile.svg"),
    ),
    (
        "response-times",
        include_str!("../examples/response-times.json"),
        include_str!("../examples/response-times.mobile.svg"),
    ),
    (
        "trial-effects",
        include_str!("../examples/trial-effects.json"),
        include_str!("../examples/trial-effects.mobile.svg"),
    ),
    (
        "product-roadmap",
        include_str!("../examples/product-roadmap.json"),
        include_str!("../examples/product-roadmap.mobile.svg"),
    ),
    (
        "revenue-to-profit",
        include_str!("../examples/revenue-to-profit.json"),
        include_str!("../examples/revenue-to-profit.mobile.svg"),
    ),
    (
        "energy-sources",
        include_str!("../examples/energy-sources.json"),
        include_str!("../examples/energy-sources.mobile.svg"),
    ),
    (
        "weekly-response",
        include_str!("../examples/weekly-response.json"),
        include_str!("../examples/weekly-response.mobile.svg"),
    ),
    (
        "permission-matrix",
        include_str!("../examples/permission-matrix.json"),
        include_str!("../examples/permission-matrix.mobile.svg"),
    ),
    (
        "regional-slope",
        include_str!("../examples/regional-slope.json"),
        include_str!("../examples/regional-slope.mobile.svg"),
    ),
    (
        "support-rank",
        include_str!("../examples/support-rank.json"),
        include_str!("../examples/support-rank.mobile.svg"),
    ),
    (
        "checkout-funnel",
        include_str!("../examples/checkout-funnel.json"),
        include_str!("../examples/checkout-funnel.mobile.svg"),
    ),
    (
        "support-tiers",
        include_str!("../examples/support-tiers.json"),
        include_str!("../examples/support-tiers.mobile.svg"),
    ),
    (
        "framework-profile",
        include_str!("../examples/framework-profile.json"),
        include_str!("../examples/framework-profile.mobile.svg"),
    ),
    (
        "monthly-rainfall",
        include_str!("../examples/monthly-rainfall.json"),
        include_str!("../examples/monthly-rainfall.mobile.svg"),
    ),
    (
        "wind-directions",
        include_str!("../examples/wind-directions.json"),
        include_str!("../examples/wind-directions.mobile.svg"),
    ),
    (
        "market-by-region",
        include_str!("../examples/market-by-region.json"),
        include_str!("../examples/market-by-region.mobile.svg"),
    ),
    (
        "product-portfolio",
        include_str!("../examples/product-portfolio.json"),
        include_str!("../examples/product-portfolio.mobile.svg"),
    ),
    (
        "election-result",
        include_str!("../examples/election-result.json"),
        include_str!("../examples/election-result.mobile.svg"),
    ),
    (
        "budget-by-department",
        include_str!("../examples/budget-by-department.json"),
        include_str!("../examples/budget-by-department.mobile.svg"),
    ),
    (
        "energy-flow",
        include_str!("../examples/energy-flow.json"),
        include_str!("../examples/energy-flow.mobile.svg"),
    ),
    (
        "response-distribution",
        include_str!("../examples/response-distribution.json"),
        include_str!("../examples/response-distribution.mobile.svg"),
    ),
    (
        "overall-survival",
        include_str!("../examples/overall-survival.json"),
        include_str!("../examples/overall-survival.mobile.svg"),
    ),
    (
        "gene-expression",
        include_str!("../examples/gene-expression.json"),
        include_str!("../examples/gene-expression.mobile.svg"),
    ),
    (
        "allometry",
        include_str!("../examples/allometry.json"),
        include_str!("../examples/allometry.mobile.svg"),
    ),
    (
        "label-places",
        include_str!("../examples/label-places.json"),
        include_str!("../examples/label-places.mobile.svg"),
    ),
    (
        "genome-scan",
        include_str!("../examples/genome-scan.json"),
        include_str!("../examples/genome-scan.mobile.svg"),
    ),
    (
        "feature-priorities",
        include_str!("../examples/feature-priorities.json"),
        include_str!("../examples/feature-priorities.mobile.svg"),
    ),
    (
        "latency-by-region",
        include_str!("../examples/latency-by-region.json"),
        include_str!("../examples/latency-by-region.mobile.svg"),
    ),
    (
        "satisfaction-by-quarter",
        include_str!("../examples/satisfaction-by-quarter.json"),
        include_str!("../examples/satisfaction-by-quarter.mobile.svg"),
    ),
    (
        "voter-movement",
        include_str!("../examples/voter-movement.json"),
        include_str!("../examples/voter-movement.mobile.svg"),
    ),
    (
        "budget-by-sector",
        include_str!("../examples/budget-by-sector.json"),
        include_str!("../examples/budget-by-sector.mobile.svg"),
    ),
    (
        "monthly-satisfaction",
        include_str!("../examples/monthly-satisfaction.json"),
        include_str!("../examples/monthly-satisfaction.mobile.svg"),
    ),
    (
        "study-selection",
        include_str!("../examples/study-selection.json"),
        include_str!("../examples/study-selection.mobile.svg"),
    ),
    (
        "court-instances",
        include_str!("../examples/court-instances.json"),
        include_str!("../examples/court-instances.mobile.svg"),
    ),
    (
        "data-tier",
        include_str!("../examples/data-tier.json"),
        include_str!("../examples/data-tier.mobile.svg"),
    ),
    (
        "warming-causes",
        include_str!("../examples/warming-causes.json"),
        include_str!("../examples/warming-causes.mobile.svg"),
    ),
    (
        "contract-review",
        include_str!("../examples/contract-review.json"),
        include_str!("../examples/contract-review.mobile.svg"),
    ),
    (
        "payment-notes",
        include_str!("../examples/payment-notes.json"),
        include_str!("../examples/payment-notes.mobile.svg"),
    ),
    (
        "payment-interfaces",
        include_str!("../examples/payment-interfaces.json"),
        include_str!("../examples/payment-interfaces.mobile.svg"),
    ),
    (
        "delivery-delays",
        include_str!("../examples/delivery-delays.json"),
        include_str!("../examples/delivery-delays.mobile.svg"),
    ),
    (
        "satisfaction-change",
        include_str!("../examples/satisfaction-change.json"),
        include_str!("../examples/satisfaction-change.mobile.svg"),
    ),
    (
        "response-swarm",
        include_str!("../examples/response-swarm.json"),
        include_str!("../examples/response-swarm.mobile.svg"),
    ),
    (
        "response-ridges",
        include_str!("../examples/response-ridges.json"),
        include_str!("../examples/response-ridges.mobile.svg"),
    ),
    (
        "topic-streams",
        include_str!("../examples/topic-streams.json"),
        include_str!("../examples/topic-streams.mobile.svg"),
    ),
    (
        "team-skills",
        include_str!("../examples/team-skills.json"),
        include_str!("../examples/team-skills.mobile.svg"),
    ),
    (
        "sprint-board",
        include_str!("../examples/sprint-board.json"),
        include_str!("../examples/sprint-board.mobile.svg"),
    ),
    (
        "shop-story-map",
        include_str!("../examples/shop-story-map.json"),
        include_str!("../examples/shop-story-map.mobile.svg"),
    ),
    (
        "customer-support-journey",
        include_str!("../examples/customer-support-journey.json"),
        include_str!("../examples/customer-support-journey.mobile.svg"),
    ),
    (
        "support-blueprint",
        include_str!("../examples/support-blueprint.json"),
        include_str!("../examples/support-blueprint.mobile.svg"),
    ),
    (
        "coffee-shop-chain",
        include_str!("../examples/coffee-shop-chain.json"),
        include_str!("../examples/coffee-shop-chain.mobile.svg"),
    ),
    (
        "platform-layers",
        include_str!("../examples/platform-layers.json"),
        include_str!("../examples/platform-layers.mobile.svg"),
    ),
    (
        "scope-nesting",
        include_str!("../examples/scope-nesting.json"),
        include_str!("../examples/scope-nesting.mobile.svg"),
    ),
    (
        "platform-exploded",
        include_str!("../examples/platform-exploded.json"),
        include_str!("../examples/platform-exploded.mobile.svg"),
    ),
    (
        "office-floor",
        include_str!("../examples/office-floor.json"),
        include_str!("../examples/office-floor.mobile.svg"),
    ),
    (
        "campus-site",
        include_str!("../examples/campus-site.json"),
        include_str!("../examples/campus-site.mobile.svg"),
    ),
    (
        "editorial-architecture",
        include_str!("../examples/editorial-architecture.json"),
        include_str!("../examples/editorial-architecture.mobile.svg"),
    ),
    (
        "editorial-classes",
        include_str!("../examples/editorial-classes.json"),
        include_str!("../examples/editorial-classes.mobile.svg"),
    ),
    (
        "editorial-flow",
        include_str!("../examples/editorial-flow.json"),
        include_str!("../examples/editorial-flow.mobile.svg"),
    ),
    (
        "editorial-sequence",
        include_str!("../examples/editorial-sequence.json"),
        include_str!("../examples/editorial-sequence.mobile.svg"),
    ),
    (
        "editorial-states",
        include_str!("../examples/editorial-states.json"),
        include_str!("../examples/editorial-states.mobile.svg"),
    ),
    (
        "release-focus",
        include_str!("../examples/release-focus.json"),
        include_str!("../examples/release-focus.mobile.svg"),
    ),
    (
        "sign-in-focus",
        include_str!("../examples/sign-in-focus.json"),
        include_str!("../examples/sign-in-focus.mobile.svg"),
    ),
    (
        "shop-focus",
        include_str!("../examples/shop-focus.json"),
        include_str!("../examples/shop-focus.mobile.svg"),
    ),
    (
        "ownership-focus",
        include_str!("../examples/ownership-focus.json"),
        include_str!("../examples/ownership-focus.mobile.svg"),
    ),
    (
        "dependencies-focus",
        include_str!("../examples/dependencies-focus.json"),
        include_str!("../examples/dependencies-focus.mobile.svg"),
    ),
    (
        "manuscript-states",
        include_str!("../examples/manuscript-states.json"),
        include_str!("../examples/manuscript-states.mobile.svg"),
    ),
    (
        "checkout-exits",
        include_str!("../examples/checkout-exits.json"),
        include_str!("../examples/checkout-exits.mobile.svg"),
    ),
];

/// Examples with a reviewed print variant: hatched bands and modeled lines on a light chart, and
/// a dark chart with a color declared as a CSS variable.
const PRINT_EXAMPLES: &[(&str, &str, &str)] = &[
    (
        "temperature-projection",
        include_str!("../examples/temperature-projection.json"),
        include_str!("../examples/temperature-projection.print.svg"),
    ),
    (
        "revenue-vs-forecast",
        include_str!("../examples/revenue-vs-forecast.json"),
        include_str!("../examples/revenue-vs-forecast.print.svg"),
    ),
    (
        "tenant-architecture",
        include_str!("../examples/tenant-architecture.json"),
        include_str!("../examples/tenant-architecture.print.svg"),
    ),
    (
        "sign-in-sequence",
        include_str!("../examples/sign-in-sequence.json"),
        include_str!("../examples/sign-in-sequence.print.svg"),
    ),
    (
        "editorial-architecture",
        include_str!("../examples/editorial-architecture.json"),
        include_str!("../examples/editorial-architecture.print.svg"),
    ),
    (
        "editorial-sequence",
        include_str!("../examples/editorial-sequence.json"),
        include_str!("../examples/editorial-sequence.print.svg"),
    ),
];

/// Examples with a reviewed social variant.
const SOCIAL_EXAMPLES: &[(&str, &str, &str)] = &[(
    "temperature-projection",
    include_str!("../examples/temperature-projection.json"),
    include_str!("../examples/temperature-projection.social.svg"),
)];

/// Views of an architecture model besides its default view, and their reviewed SVGs.
const VIEW_EXAMPLES: &[(&str, &str, &str, &str)] = &[
    (
        "shop-views",
        "checkout",
        include_str!("../examples/shop-views.json"),
        include_str!("../examples/shop-views.checkout.svg"),
    ),
    (
        "service-perspectives",
        "debt",
        include_str!("../examples/service-perspectives.json"),
        include_str!("../examples/service-perspectives.debt.svg"),
    ),
    (
        "api-environments",
        "production",
        include_str!("../examples/api-environments.json"),
        include_str!("../examples/api-environments.production.svg"),
    ),
    (
        "booking-deployment",
        "logical",
        include_str!("../examples/booking-deployment.json"),
        include_str!("../examples/booking-deployment.logical.svg"),
    ),
];

/// The committed SVGs are the reviewed reference output. Each example must render to exactly the
/// bytes that are checked into `examples/`, on every supported platform.
#[test]
fn every_example_matches_its_reviewed_svg() {
    for &(name, specification, expected) in EXAMPLES {
        let actual = render_json(specification, RenderFormat::Svg, &RenderOptions::default())
            .unwrap_or_else(|error| panic!("{name} should render: {error}"));
        assert_eq!(
            actual.content, expected,
            "{name} drifted from its reviewed SVG"
        );
    }
}

/// The HTML profile of every example is reference output too, read from `examples/` next to its
/// SVG.
#[test]
fn every_example_matches_its_reviewed_html() {
    for &(name, specification, _) in EXAMPLES {
        let expected = std::fs::read_to_string(format!("examples/{name}.html"))
            .unwrap_or_else(|error| panic!("{name} should have a reviewed HTML file: {error}"));
        let actual = render_json(specification, RenderFormat::Html, &RenderOptions::default())
            .unwrap_or_else(|error| panic!("{name} should render its HTML: {error}"));
        assert_eq!(
            actual.content, expected,
            "{name} drifted from its reviewed HTML"
        );
    }
}

/// The mobile variant is reference output too.
#[test]
fn every_mobile_variant_matches_its_reviewed_svg() {
    for &(name, specification, expected) in MOBILE_EXAMPLES {
        let actual = render_json(
            specification,
            RenderFormat::Svg,
            &RenderOptions {
                variant: Variant::Mobile,
                ..RenderOptions::default()
            },
        )
        .unwrap_or_else(|error| panic!("{name} should render its mobile variant: {error}"));
        assert_eq!(
            actual.content, expected,
            "{name} drifted from its reviewed mobile SVG"
        );
    }
}

/// The classes named in the selectors of `css` for which `keep` holds.
fn styled_classes(css: &str, keep: impl Fn(&str) -> bool) -> std::collections::BTreeSet<&str> {
    css.split('}')
        .filter_map(|rule| rule.rsplit_once('{'))
        .flat_map(|(selectors, _)| selectors.split(','))
        .filter(|selector| keep(selector))
        .flat_map(|selector| selector.split(['.', ' ', ':', '>', '{']))
        .filter(|name| name.starts_with("chartlet-"))
        .collect()
}

/// With external styles the shared stylesheet styles whatever the chart's own one would, except
/// for the declared layer colors, which the SVG still carries itself.
#[test]
fn the_shared_stylesheet_styles_every_class_of_every_example() {
    let sheet = chartlet::stylesheet();
    for &(name, specification, inline) in EXAMPLES {
        let external = render_json(
            specification,
            RenderFormat::Svg,
            &RenderOptions {
                styles: chartlet::Styles::External,
                ..RenderOptions::default()
            },
        )
        .unwrap_or_else(|error| panic!("{name} should render: {error}"))
        .content;
        let chart_type = attributes(&external, "class")[0]
            .split(' ')
            .find(|class| class.starts_with("chartlet-type-"))
            .unwrap_or_else(|| panic!("{name} should name its type"));
        // A theme is a second class on the root: `.chartlet-type-flow.chartlet-look-editorial`.
        let scopes = [format!(".{chart_type} "), format!(".{chart_type}.")];
        let (style, body) = inline.split_once("</style>").expect("a style");
        let shared = styled_classes(&sheet, |selector| {
            selector.contains(".chartlet-root")
                || scopes.iter().any(|scope| selector.contains(scope))
        });
        let own = styled_classes(style, |_| true);
        for class in attributes(body, "class")
            .into_iter()
            .flat_map(|classes| classes.split(' '))
            .filter(|class| own.contains(class) && !class.starts_with("chartlet-style-"))
        {
            assert!(shared.contains(class), "{name}: {class} of {chart_type}");
        }
    }
}

/// The views besides the default view are reference output too.
#[test]
fn every_view_matches_its_reviewed_svg() {
    for &(name, view, specification, expected) in VIEW_EXAMPLES {
        let actual = render_json(
            specification,
            RenderFormat::Svg,
            &RenderOptions {
                view: Some(view.to_owned()),
                ..RenderOptions::default()
            },
        )
        .unwrap_or_else(|error| panic!("{name} should render its view {view}: {error}"));
        assert_eq!(
            actual.content, expected,
            "{name} drifted from its reviewed SVG of the view {view}"
        );
    }
}

fn all_views(id_prefix: Option<&str>) -> RenderOptions {
    RenderOptions {
        all_views: true,
        id_prefix: id_prefix.map(str::to_owned),
        ..RenderOptions::default()
    }
}

/// The page of all views of a model is reference output too.
#[test]
fn the_page_of_all_views_matches_its_reviewed_html() {
    let actual = render_json(
        include_str!("../examples/shop-views.json"),
        RenderFormat::Html,
        &all_views(None),
    )
    .expect("shop-views should render all its views");
    assert_eq!(
        actual.content,
        include_str!("../examples/shop-views.all.html"),
        "shop-views drifted from its reviewed page of all views"
    );
}

/// The values of every `name="…"` attribute in `html`.
fn attributes<'a>(html: &'a str, name: &str) -> Vec<&'a str> {
    let marker = format!(" {name}=\"");
    html.split(&marker)
        .skip(1)
        .map(|rest| &rest[..rest.find('"').expect("a closed attribute")])
        .collect()
}

/// On the page of all views every ID is unique, every link of the navigation leads to a section
/// on the page, the default view comes first, and the page renders the same bytes again.
#[test]
fn the_page_of_all_views_has_unique_ids_and_working_links() {
    for &(_, _, specification, _) in VIEW_EXAMPLES {
        for prefix in [None, Some("arch")] {
            let render = || {
                render_json(specification, RenderFormat::Html, &all_views(prefix))
                    .expect("every view should render")
                    .content
            };
            let page = render();
            assert_eq!(page, render(), "the page renders the same bytes again");
            let ids = attributes(&page, "id");
            let mut unique = ids.clone();
            unique.sort_unstable();
            unique.dedup();
            assert_eq!(unique.len(), ids.len(), "an ID occurs twice");
            let nav = &page[..page.find("</nav>").expect("a navigation")];
            let links = attributes(nav, "href");
            let views = ChartSpec::from_json(specification)
                .expect("the example parses")
                .view_keys()
                .len();
            assert_eq!(links.len(), views, "one link per view");
            for link in links {
                let target = link.strip_prefix('#').expect("an in-page link");
                assert!(ids.contains(&target), "{target} is not on the page");
                assert!(
                    page.contains(&format!("<section class=\"chartlet-view\" id=\"{target}\""))
                );
            }
            if let Some(prefix) = prefix {
                assert!(
                    page.starts_with(&format!("<div class=\"chartlet-views\" id=\"{prefix}\""))
                );
            }
        }
    }
    let default = render_json(
        include_str!("../examples/shop-views.json"),
        RenderFormat::Html,
        &RenderOptions::default(),
    )
    .expect("the default view renders")
    .content;
    let page = include_str!("../examples/shop-views.all.html");
    let first = page.find("<figcaption>").expect("a figure");
    assert_eq!(
        &page[first..first + 40],
        &default[default.find("<figcaption>").expect("a figure")..][..40]
    );
}

fn print_options() -> RenderOptions {
    RenderOptions {
        variant: Variant::Print,
        ..RenderOptions::default()
    }
}

/// The print variant is reference output too.
#[test]
fn every_print_variant_matches_its_reviewed_svg() {
    for &(name, specification, expected) in PRINT_EXAMPLES {
        let actual = render_json(specification, RenderFormat::Svg, &print_options())
            .unwrap_or_else(|error| panic!("{name} should render its print variant: {error}"));
        assert_eq!(
            actual.content, expected,
            "{name} drifted from its reviewed print SVG"
        );
    }
}

/// No example's print variant leaves a color to CSS custom properties, `currentColor` or a rule
/// that needs a browser.
#[test]
fn every_print_variant_carries_literal_colors_only() {
    for &(name, specification, _) in EXAMPLES {
        let svg = render_json(specification, RenderFormat::Svg, &print_options())
            .unwrap_or_else(|error| panic!("{name} should render its print variant: {error}"))
            .content;
        for needle in [
            "var(",
            "--chartlet",
            "currentColor",
            ":has(",
            "@container",
            "[class",
        ] {
            assert!(
                !svg.contains(needle),
                "{name}'s print variant contains {needle}"
            );
        }
    }
}

/// The social variant is reference output too.
#[test]
fn every_social_variant_matches_its_reviewed_svg() {
    for &(name, specification, expected) in SOCIAL_EXAMPLES {
        let actual = render_json(
            specification,
            RenderFormat::Svg,
            &RenderOptions {
                variant: Variant::Social,
                ..RenderOptions::default()
            },
        )
        .unwrap_or_else(|error| panic!("{name} should render its social variant: {error}"));
        assert_eq!(
            actual.content, expected,
            "{name} drifted from its reviewed social SVG"
        );
    }
}

/// Every example renders a social variant at 1200 × 630 with literal colors only and without the
/// tooltips of its marks.
#[test]
fn every_social_variant_is_a_resolved_1200_by_630_canvas() {
    for &(name, specification, _) in EXAMPLES {
        let svg = render_json(
            specification,
            RenderFormat::Svg,
            &RenderOptions {
                variant: Variant::Social,
                ..RenderOptions::default()
            },
        )
        .unwrap_or_else(|error| panic!("{name} should render its social variant: {error}"))
        .content;
        assert!(
            svg.starts_with(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1200\" height=\"630\" viewBox=\"0 0 1200 630\""
            ),
            "{name}'s social variant is not 1200 × 630"
        );
        for needle in ["var(", "--chartlet", "currentColor", ":has(", "<title>"] {
            assert!(
                !svg.contains(needle),
                "{name}'s social variant contains {needle}"
            );
        }
    }
}

/// The examples without a reference in [`EXAMPLES`], as name and specification, by name.
fn examples_without_reference() -> Vec<(String, String)> {
    let mut missing: Vec<(String, String)> = example_files()
        .into_iter()
        .filter_map(|file| {
            let name = file.strip_suffix(".json")?.to_owned();
            (!EXAMPLES.iter().any(|(known, _, _)| *known == name)).then(|| {
                let specification =
                    std::fs::read_to_string(format!("examples/{file}")).expect("readable example");
                (name, specification)
            })
        })
        .collect();
    missing.sort();
    missing
}

/// The names of the files in `examples/`.
fn example_files() -> Vec<String> {
    std::fs::read_dir("examples")
        .expect("the examples directory should exist")
        .map(|entry| {
            let entry = entry.expect("readable entry");
            entry.file_name().to_str().expect("a UTF-8 name").to_owned()
        })
        .collect()
}

/// Every committed SVG and HTML file has its place in a catalog above, so none of them can
/// drift unnoticed.
#[test]
fn every_rendered_example_has_a_reference() {
    let missing: Vec<String> = examples_without_reference()
        .into_iter()
        .map(|(name, _)| format!("{name}.json"))
        .collect();
    assert!(
        missing.is_empty(),
        "examples without a reference: {missing:?}"
    );

    let mut catalogued: Vec<String> = Vec::new();
    for &(name, _, _) in EXAMPLES {
        catalogued.extend([format!("{name}.svg"), format!("{name}.html")]);
    }
    for (catalog, suffix) in [
        (MOBILE_EXAMPLES, "mobile"),
        (PRINT_EXAMPLES, "print"),
        (SOCIAL_EXAMPLES, "social"),
    ] {
        catalogued.extend(
            catalog
                .iter()
                .map(|(name, _, _)| format!("{name}.{suffix}.svg")),
        );
    }
    catalogued.extend(
        VIEW_EXAMPLES
            .iter()
            .map(|(name, view, _, _)| format!("{name}.{view}.svg")),
    );
    catalogued.push("shop-views.all.html".to_owned());
    let mut unlisted: Vec<String> = example_files()
        .into_iter()
        .filter(|file| {
            std::path::Path::new(file)
                .extension()
                .is_some_and(|extension| extension == "svg" || extension == "html")
                && !catalogued.contains(file)
        })
        .collect();
    unlisted.sort();
    assert!(
        unlisted.is_empty(),
        "files in examples/ without an entry in tests/golden.rs: {unlisted:?}"
    );
}

/// Writes a visual report of every reference above against the current rendering, plus the
/// examples without one, to `target/tmp/golden-report/index.html`:
/// `cargo test --test golden visual_report -- --ignored --nocapture`. It shows the changed
/// references by default and never fails on a difference or accepts one.
#[test]
#[ignore = "writes a local report for review; run on demand"]
fn visual_report() {
    let missing = examples_without_reference();
    let directory = report::directory();
    let summary = report::write(&directory, &report_entries(), &missing)
        .expect("the report should be written");
    println!(
        "{} changed, {} failed, {} unchanged, {} without reference: {}",
        summary.changed,
        summary.failed,
        summary.unchanged,
        summary.missing,
        directory.join("index.html").display()
    );
}

/// Every reference of the catalogs above, with the options its variant renders with.
fn report_entries() -> Vec<report::Entry<'static>> {
    let catalogs = [
        ("desktop", EXAMPLES, Variant::Desktop),
        ("mobile", MOBILE_EXAMPLES, Variant::Mobile),
        ("print", PRINT_EXAMPLES, Variant::Print),
        ("social", SOCIAL_EXAMPLES, Variant::Social),
    ];
    catalogs
        .into_iter()
        .flat_map(|(label, catalog, variant)| {
            catalog
                .iter()
                .map(move |&(name, specification, reference)| report::Entry {
                    name,
                    variant: label,
                    specification,
                    reference,
                    options: RenderOptions {
                        variant,
                        ..RenderOptions::default()
                    },
                })
        })
        .collect()
}

/// An altered reference of a flow chart, an architecture diagram and a data chart appears in the
/// report with both versions; an untouched one counts as unchanged.
#[test]
fn visual_report_tells_altered_references_from_unchanged_ones() {
    let altered = [
        ("release-flow", "desktop"),
        ("tenant-architecture", "mobile"),
        ("monthly-revenue", "desktop"),
    ];
    let mut entries: Vec<report::Entry> = report_entries()
        .into_iter()
        .filter(|entry| {
            altered.contains(&(entry.name, entry.variant))
                || (entry.name, entry.variant) == ("quarterly-change", "desktop")
        })
        .collect();
    let references: Vec<String> = entries
        .iter()
        .map(|entry| {
            entry
                .reference
                .replacen("<title", "<title data-altered=\"\"", 1)
        })
        .collect();
    for (entry, reference) in entries.iter_mut().zip(&references) {
        if altered.contains(&(entry.name, entry.variant)) {
            entry.reference = reference;
        }
    }
    let directory = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("golden-report-check");
    let summary = report::write(&directory, &entries, &[]).expect("the report should be written");
    assert_eq!(
        (summary.changed, summary.unchanged, summary.failed),
        (3, 1, 0)
    );
    let page = std::fs::read_to_string(directory.join("index.html")).expect("the report page");
    for file in [
        "release-flow",
        "tenant-architecture.mobile",
        "monthly-revenue",
    ] {
        for version in ["reference", "current"] {
            assert!(page.contains(&format!("<img src=\"svg/{file}.{version}.svg\"")));
            assert!(directory.join(format!("svg/{file}.{version}.svg")).exists());
        }
    }
    assert!(page.contains("<section class=\"card unchanged\"><h2>quarterly-change"));
    assert!(
        !page.contains("<svg"),
        "the report embeds every SVG as an image of its own"
    );
}
