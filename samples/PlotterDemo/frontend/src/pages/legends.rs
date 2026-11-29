//! Catalogue group `legends`: legends. Every model is the same four line series (eight in the last one) with a
//! different legend.

use codebrix_plotter::axes::{AxisPosition, LinearAxis};
use codebrix_plotter::legends::{Legend, LegendBaseCommon, LegendItemOrder, LegendOrientation, LegendPlacement, LegendPosition, LegendSymbolPlacement};
use codebrix_plotter::series::LineSeries;
use codebrix_plotter::{DataPoint, HorizontalAlignment, MarkerType, PlotModel, PlotterColor, PlotterColors};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "legends",
    title: "Legends",
    description: "Legends: positions inside and outside, orientation, a title, styling, groups, two keyed legends, a maximum width.",
    plots: &[
        PlotEntry { id: "legend-inside-topright", description: "Legend inside the plot area at TopRight (default orientation).", build: legend_inside_topright },
        PlotEntry { id: "legend-outside-right-title", description: "Legend outside on the right (RightTop), vertical, with a legend title.", build: legend_outside_right_title },
        PlotEntry { id: "legend-bottom-horizontal", description: "Legend outside at BottomCenter, horizontal.", build: legend_bottom_horizontal },
        PlotEntry { id: "legend-left-middle", description: "Legend outside at LeftMiddle.", build: legend_left_middle },
        PlotEntry { id: "legend-topcenter-inside-horizontal", description: "Legend inside at TopCenter, horizontal.", build: legend_topcenter_inside_horizontal },
        PlotEntry { id: "legend-styled", description: "Legend inside BottomRight with background, border, symbol on the right, reversed order, right-aligned items.", build: legend_styled },
        PlotEntry { id: "legend-groups", description: "Series group names in an outside RightTop legend.", build: legend_groups },
        PlotEntry { id: "legend-two-keyed", description: "Two legends selected by key / legend key: one TopLeft inside, one BottomRight inside.", build: legend_two_keyed },
        PlotEntry { id: "legend-wrapped-columns", description: "Eight series in a horizontal TopCenter legend limited by a maximum width of 320 (wraps into rows).", build: legend_wrapped_columns },
    ],
};

const TITLES: [&str; 4] = ["Alpha", "Beta", "Gamma", "Delta"];

fn line(title: &str, k: usize) -> LineSeries {
    let mut s = LineSeries::from_points((0..=10).map(|i| DataPoint::new(i as f64, (k as f64 + 1.0) * (i as f64).sqrt() + (i as f64).sin())));
    s.title = title.into();
    s.marker_type = MarkerType::Circle;
    s.marker_size = 3.0;
    s
}

/// The group's model: two linear axes and the four series Alpha..Delta; `finish` adds the legend (and any change).
fn four(title: &str, finish: impl FnOnce(&mut PlotModel)) -> PlotModel {
    let mut m = PlotModel { title: title.into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    for (k, t) in TITLES.iter().enumerate() {
        m.series.push(line(t, k));
    }
    finish(&mut m);
    as_in_the_catalogue(m)
}

fn at(position: LegendPosition, placement: LegendPlacement) -> Legend {
    Legend::new(position, placement)
}

fn legend_inside_topright() -> PlotModel {
    four("Legend inside, TopRight", |m| { m.legends.push(at(LegendPosition::TopRight, LegendPlacement::Inside)); })
}

fn legend_outside_right_title() -> PlotModel {
    four("Legend outside, RightTop, with title", |m| {
        let mut l = at(LegendPosition::RightTop, LegendPlacement::Outside);
        l.legend_orientation = LegendOrientation::Vertical;
        l.legend_title = "Series".into();
        m.legends.push(l);
    })
}

fn legend_bottom_horizontal() -> PlotModel {
    four("Legend outside, BottomCenter, horizontal", |m| {
        let mut l = at(LegendPosition::BottomCenter, LegendPlacement::Outside);
        l.legend_orientation = LegendOrientation::Horizontal;
        m.legends.push(l);
    })
}

fn legend_left_middle() -> PlotModel {
    four("Legend outside, LeftMiddle", |m| { m.legends.push(at(LegendPosition::LeftMiddle, LegendPlacement::Outside)); })
}

fn legend_topcenter_inside_horizontal() -> PlotModel {
    four("Legend inside, TopCenter, horizontal", |m| {
        let mut l = at(LegendPosition::TopCenter, LegendPlacement::Inside);
        l.legend_orientation = LegendOrientation::Horizontal;
        m.legends.push(l);
    })
}

fn legend_styled() -> PlotModel {
    four("Styled legend", |m| {
        let mut l = at(LegendPosition::BottomRight, LegendPlacement::Inside);
        l.legend_background = PlotterColor::from_argb(220, 255, 255, 240);
        l.legend_border = PlotterColors::BLACK;
        l.legend_border_thickness = 1.0;
        l.legend_symbol_placement = LegendSymbolPlacement::Right;
        l.legend_item_order = LegendItemOrder::Reverse;
        l.legend_item_alignment = HorizontalAlignment::Right;
        l.legend_title = "Reversed".into();
        l.legend_font_size = 14.0;
        l.legend_symbol_length = 24.0;
        m.legends.push(l);
    })
}

fn legend_groups() -> PlotModel {
    four("Legend groups", |m| {
        for i in 0..4 {
            if let Some(s) = m.series.get_as_mut::<LineSeries>(i) {
                s.series_group_name = if i < 2 { "Group one".into() } else { "Group two".into() };
            }
        }
        m.legends.push(at(LegendPosition::RightTop, LegendPlacement::Outside));
    })
}

fn legend_two_keyed() -> PlotModel {
    four("Two legends", |m| {
        for i in 0..4 {
            if let Some(s) = m.series.get_as_mut::<LineSeries>(i) {
                s.legend_key = if i < 2 { "a".into() } else { "b".into() };
            }
        }
        m.legends.push(Legend { legend: LegendBaseCommon { key: "a".into(), legend_position: LegendPosition::TopLeft, legend_placement: LegendPlacement::Inside, legend_title: "Legend a".into(), ..Default::default() }, ..Default::default() });
        m.legends.push(Legend { legend: LegendBaseCommon { key: "b".into(), legend_position: LegendPosition::BottomRight, legend_placement: LegendPlacement::Inside, legend_title: "Legend b".into(), ..Default::default() }, ..Default::default() });
    })
}

fn legend_wrapped_columns() -> PlotModel {
    four("Legend max width", |m| {
        for k in 4..8 {
            m.series.push(line(&format!("Series {}", k + 1), k));
        }
        let mut l = at(LegendPosition::TopCenter, LegendPlacement::Outside);
        l.legend_orientation = LegendOrientation::Horizontal;
        l.legend_max_width = 320.0;
        m.legends.push(l);
    })
}
