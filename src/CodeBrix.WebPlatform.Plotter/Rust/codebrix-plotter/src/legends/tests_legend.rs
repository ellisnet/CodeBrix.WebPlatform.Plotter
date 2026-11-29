//! Legend tests: every observed .NET legend case rebuilt with this crate's API and compared -
//! plot area, plot-and-axis area, legend rectangles and the draw record call for call (axis
//! ticks and labels left out) - plus the render order, clip sharing and selection cases of the
//! same observation run, hit-testing, and the deliberate differences.

use super::tests_observed_legends::OBSERVED_LEGENDS;
use super::tests_support::{base_model, compare_case, StandInSeries};
use super::*;
use crate::annotations::{AnnotationLayer, LineAnnotation, TextAnnotation};
use crate::axes::{AxisLayer, AxisPosition, LinearAxis};
use crate::model::HitTestArguments;
use crate::rendering::{DrawCall, RecordingRenderContext};
use crate::{DataPoint, HorizontalAlignment, PlotModel, PlotterColors, PlotterRect, PlotterThickness, ScreenPoint, TitleHorizontalAlignment};

fn with(n: usize, f: impl FnOnce(&mut PlotModel)) -> PlotModel {
    let mut m = base_model(n);
    f(&mut m);
    m
}

fn legend(f: impl FnOnce(&mut Legend)) -> Legend {
    let mut l = Legend::default();
    f(&mut l);
    l
}

fn one(n: usize, f: impl FnOnce(&mut Legend)) -> PlotModel {
    with(n, |m| {
        m.legends.push(legend(f));
    })
}

fn series(m: &mut PlotModel, i: usize) -> &mut StandInSeries {
    m.series.get_as_mut::<StandInSeries>(i).unwrap()
}

fn position(s: &str) -> LegendPosition {
    use LegendPosition::*;
    [TopLeft, TopCenter, TopRight, BottomLeft, BottomCenter, BottomRight, LeftTop, LeftMiddle, LeftBottom, RightTop, RightMiddle, RightBottom].into_iter().find(|p| format!("{p:?}") == s).unwrap()
}

/// The model of an observed case (the observation program's code, in Rust), or `None`.
pub(super) fn legend_case(label: &str) -> Option<PlotModel> {
    use LegendOrientation::Horizontal as Hor;
    use LegendPlacement::{Inside, Outside};
    use LegendPosition::*;
    if let Some(rest) = label.strip_prefix("pos ") {
        let parts: Vec<&str> = rest.split(' ').collect();
        let (p, pl, o) = (position(parts[0]), if parts[1] == "Inside" { Inside } else { Outside }, if parts[2] == "Vertical" { LegendOrientation::Vertical } else { Hor });
        return Some(one(3, |l| {
            l.legend_position = p;
            l.legend_placement = pl;
            l.legend_orientation = o;
        }));
    }
    let groups = |m: &mut PlotModel, names: &[(usize, &str)]| {
        for (i, n) in names {
            series(m, *i).series.series_group_name = n.to_string();
        }
    };
    let untitled = |m: &mut PlotModel| {
        m.series.push(StandInSeries::new("", vec![DataPoint::new(0.0, 0.0), DataPoint::new(1.0, 1.0)]));
    };
    Some(match label {
        "title outside RightTop" => one(3, |l| {
            l.legend_placement = Outside;
            l.legend_title = "Series".into();
        }),
        "long title inside" => one(3, |l| l.legend_title = "A much longer legend title".into()),
        "title horizontal TopCenter outside" => one(3, |l| {
            l.legend_placement = Outside;
            l.legend_position = TopCenter;
            l.legend_orientation = Hor;
            l.legend_title = "Series".into();
        }),
        "title font 16 colour" => one(3, |l| {
            l.legend_title = "T".into();
            l.legend_title_font_size = 16.0;
            l.legend_title_color = PlotterColors::BLUE;
            l.legend_title_font = "TF".into();
            l.legend_font = "IF".into();
            l.legend_text_color = PlotterColors::RED;
            l.legend_font_size = 10.0;
            l.legend_font_weight = 700.0;
        }),
        "groups vertical outside" => with(4, |m| {
            groups(m, &[(0, "One"), (1, "One"), (2, "Two"), (3, "Two")]);
            m.legends.push(legend(|l| l.legend_placement = Outside));
        }),
        "groups vertical some ungrouped" => with(4, |m| {
            groups(m, &[(1, "G"), (3, "G")]);
            m.legends.push(Legend::default());
        }),
        "groups horizontal" => with(4, |m| {
            groups(m, &[(0, "One"), (1, "One"), (2, "Two"), (3, "Two")]);
            m.legends.push(legend(|l| {
                l.legend_orientation = Hor;
                l.legend_position = TopCenter;
            }));
        }),
        "groups font" => with(4, |m| {
            groups(m, &[(0, "One"), (1, "One"), (2, "Two"), (3, "Two")]);
            m.legends.push(legend(|l| {
                l.group_name_font = "GF".into();
                l.group_name_font_size = 15.0;
                l.group_name_font_weight = 700.0;
                l.legend_title = "T".into();
            }));
        }),
        "maxwidth horizontal 8" => one(8, |l| {
            l.legend_placement = Outside;
            l.legend_position = TopCenter;
            l.legend_orientation = Hor;
            l.legend_max_width = 200.0;
        }),
        "maxwidth horizontal 8 inside" => one(8, |l| {
            l.legend_position = TopCenter;
            l.legend_orientation = Hor;
            l.legend_max_width = 250.0;
        }),
        "horizontal 8 no max outside bottom" => one(8, |l| {
            l.legend_placement = Outside;
            l.legend_position = BottomCenter;
            l.legend_orientation = Hor;
        }),
        "maxheight vertical 8 outside" => one(8, |l| {
            l.legend_placement = Outside;
            l.legend_max_height = 80.0;
        }),
        "maxheight vertical 8 inside" => one(8, |l| l.legend_max_height = 100.0),
        "vertical 8 small height outside" => one(8, |l| l.legend_placement = Outside),
        "vertical 8 small height inside" => one(8, |_| {}),
        "maxwidth vertical" => one(3, |l| {
            l.legend_max_width = 40.0;
            l.legend_placement = Outside;
        }),
        "reverse" => one(3, |l| l.legend_item_order = LegendItemOrder::Reverse),
        "symbol right" => one(3, |l| l.legend_symbol_placement = LegendSymbolPlacement::Right),
        "align center" => one(3, |l| {
            l.legend_item_alignment = HorizontalAlignment::Center;
            l.legend_title = "Title".into();
        }),
        "align right" => one(3, |l| l.legend_item_alignment = HorizontalAlignment::Right),
        "align right symbol right" => one(3, |l| {
            l.legend_item_alignment = HorizontalAlignment::Right;
            l.legend_symbol_placement = LegendSymbolPlacement::Right;
        }),
        "horizontal symbol right align center" => one(3, |l| {
            l.legend_orientation = Hor;
            l.legend_symbol_placement = LegendSymbolPlacement::Right;
            l.legend_item_alignment = HorizontalAlignment::Center;
        }),
        "background border" => one(3, |l| {
            l.legend_background = PlotterColors::LIGHT_YELLOW;
            l.legend_border = PlotterColors::BLACK;
            l.legend_border_thickness = 2.0;
        }),
        "background only" => one(3, |l| l.legend_background = PlotterColors::LIGHT_YELLOW),
        "spacings" => one(3, |l| {
            l.legend_line_spacing = 4.0;
            l.legend_item_spacing = 10.0;
            l.legend_column_spacing = 20.0;
            l.legend_symbol_length = 30.0;
            l.legend_symbol_margin = 10.0;
            l.legend_padding = 2.0;
            l.legend_margin = 0.0;
            l.legend_max_height = 50.0;
        }),
        "spacings horizontal" => one(3, |l| {
            l.legend_orientation = Hor;
            l.legend_line_spacing = 4.0;
            l.legend_item_spacing = 10.0;
            l.legend_column_spacing = 20.0;
            l.legend_symbol_length = 30.0;
            l.legend_symbol_margin = 10.0;
            l.legend_padding = 2.0;
            l.legend_margin = 3.0;
            l.legend_max_width = 150.0;
        }),
        "invisible shown" => with(3, |m| {
            series(m, 1).series.is_visible = false;
            m.legends.push(Legend::default());
        }),
        "invisible hidden" => with(3, |m| {
            series(m, 1).series.is_visible = false;
            m.legends.push(legend(|l| l.show_invisible_series = false));
        }),
        "invisible text colour" => with(3, |m| {
            series(m, 1).series.is_visible = false;
            m.legends.push(legend(|l| l.series_invisible_text_color = PlotterColors::RED));
        }),
        "render in legend false, empty title" => with(4, |m| {
            series(m, 1).series.render_in_legend = false;
            series(m, 2).series.title = String::new();
            m.legends.push(Legend::default());
        }),
        "two keyed" => with(4, |m| {
            for (i, k) in [(0, "a"), (1, "a"), (2, "b"), (3, "b")] {
                series(m, i).series.legend_key = k.into();
            }
            m.legends.push(legend(|l| {
                l.key = "a".into();
                l.legend_position = TopLeft;
                l.legend_title = "a".into();
            }));
            m.legends.push(legend(|l| {
                l.key = "b".into();
                l.legend_position = BottomRight;
                l.legend_title = "b".into();
            }));
        }),
        "two legends one keyed series unkeyed" => with(4, |m| {
            series(m, 2).series.legend_key = "b".into();
            series(m, 3).series.legend_key = "zz".into();
            m.legends.push(legend(|l| l.legend_position = TopLeft));
            m.legends.push(legend(|l| {
                l.key = "b".into();
                l.legend_position = BottomRight;
            }));
        }),
        "two unkeyed legends" => with(2, |m| {
            m.legends.push(legend(|l| l.legend_position = TopLeft));
            m.legends.push(legend(|l| l.legend_position = BottomRight));
        }),
        "two outside same side" => with(4, |m| {
            series(m, 2).series.legend_key = "b".into();
            series(m, 3).series.legend_key = "b".into();
            m.legends.push(legend(|l| l.legend_placement = Outside));
            m.legends.push(legend(|l| {
                l.key = "b".into();
                l.legend_placement = Outside;
                l.legend_position = RightBottom;
            }));
        }),
        "two outside different sides" => with(4, |m| {
            series(m, 2).series.legend_key = "b".into();
            series(m, 3).series.legend_key = "b".into();
            m.legends.push(legend(|l| l.legend_placement = Outside));
            m.legends.push(legend(|l| {
                l.key = "b".into();
                l.legend_placement = Outside;
                l.legend_position = BottomLeft;
                l.legend_orientation = Hor;
            }));
        }),
        "full extent LeftMiddle" => one(3, |l| {
            l.legend_placement = Outside;
            l.legend_position = LeftMiddle;
            l.allow_use_full_extent = true;
        }),
        "full extent TopCenter" => one(3, |l| {
            l.legend_placement = Outside;
            l.legend_position = TopCenter;
            l.allow_use_full_extent = true;
        }),
        "full extent BottomRight horizontal" => one(3, |l| {
            l.legend_placement = Outside;
            l.legend_position = BottomRight;
            l.legend_orientation = Hor;
            l.allow_use_full_extent = true;
        }),
        "model legend hidden" => with(3, |m| {
            m.is_legend_visible = false;
            m.legends.push(legend(|l| l.legend_placement = Outside));
        }),
        "legend hidden" => one(3, |l| {
            l.is_legend_visible = false;
            l.legend_placement = Outside;
        }),
        "title and outside TopLeft" => with(3, |m| {
            m.title = "Title".into();
            m.subtitle = "Sub".into();
            m.legends.push(legend(|l| {
                l.legend_placement = Outside;
                l.legend_position = TopLeft;
            }));
        }),
        "title and outside RightTop view-centred" => with(3, |m| {
            m.title = "Title".into();
            m.title_horizontal_alignment = TitleHorizontalAlignment::CenteredWithinView;
            m.legends.push(legend(|l| l.legend_placement = Outside));
        }),
        "no titled series" => with(0, |m| {
            untitled(m);
            m.legends.push(legend(|l| {
                l.legend_placement = Outside;
                l.legend_title = "Only title".into();
            }));
        }),
        "no titled series no title" => with(0, |m| {
            untitled(m);
            m.legends.push(legend(|l| l.legend_placement = Outside));
        }),
        "multiline title item" => with(2, |m| {
            series(m, 0).series.title = "Two\nlines".into();
            m.legends.push(legend(|l| l.legend_title = "A\nB".into()));
        }),
        "model font defaults" => with(2, |m| {
            m.default_font = "DF".into();
            m.default_font_size = 10.0;
            m.text_color = PlotterColors::GRAY;
            m.legends.push(legend(|l| l.legend_title = "T".into()));
        }),
        "element font" => one(2, |l| {
            l.font = "EF".into();
            l.font_size = 9.0;
            l.text_color = PlotterColors::GREEN;
            l.legend_title = "T".into();
        }),
        "padded model outside right" => with(3, |m| {
            m.padding = PlotterThickness::new(20.0, 10.0, 30.0, 5.0);
            m.legends.push(legend(|l| l.legend_placement = Outside));
        }),
        "plot margins fixed outside right" => with(3, |m| {
            m.plot_margins = PlotterThickness::new(50.0, 20.0, 30.0, 40.0);
            m.legends.push(legend(|l| l.legend_placement = Outside));
        }),
        "legend margin 0 outside bottom" => one(3, |l| {
            l.legend_placement = Outside;
            l.legend_position = BottomLeft;
            l.legend_margin = 0.0;
            l.legend_padding = 0.0;
        }),
        "vertical 3 inside maxwidth 30" => one(3, |l| l.legend_max_width = 30.0),
        "long title pad 2" => one(3, |l| {
            l.legend_title = "A much longer legend title".into();
            l.legend_padding = 2.0;
        }),
        "long title pad 15" => one(3, |l| {
            l.legend_title = "A much longer legend title".into();
            l.legend_padding = 15.0;
        }),
        "long title horizontal" => one(2, |l| {
            l.legend_title = "A much longer legend title here".into();
            l.legend_orientation = Hor;
            l.legend_position = TopLeft;
        }),
        "long title font 20" => one(3, |l| {
            l.legend_title = "A much longer legend title".into();
            l.legend_title_font_size = 20.0;
        }),
        "no items font 20" => with(0, |m| {
            untitled(m);
            m.legends.push(legend(|l| {
                l.legend_title = "Only title".into();
                l.legend_font_size = 20.0;
                l.legend_title_font_size = 10.0;
            }));
        }),
        "no items horizontal" => with(0, |m| {
            untitled(m);
            m.legends.push(legend(|l| {
                l.legend_title = "Only title".into();
                l.legend_orientation = Hor;
                l.legend_position = TopLeft;
            }));
        }),
        "groups first grouped" => with(4, |m| {
            groups(m, &[(0, "G"), (2, "H")]);
            m.legends.push(Legend::default());
        }),
        "groups reverse" => with(4, |m| {
            groups(m, &[(0, "G"), (1, "G"), (2, "H")]);
            m.legends.push(legend(|l| l.legend_item_order = LegendItemOrder::Reverse));
        }),
        "groups long name" => with(2, |m| {
            groups(m, &[(0, "A long group name")]);
            m.legends.push(Legend::default());
        }),
        "groups long name horizontal" => with(2, |m| {
            groups(m, &[(0, "Gx")]);
            m.legends.push(legend(|l| {
                l.legend_orientation = Hor;
                l.legend_position = TopLeft;
                l.legend_item_spacing = 10.0;
            }));
        }),
        "groups columns" => with(8, |m| {
            for i in 0..8 {
                series(m, i).series.series_group_name = if i < 3 { "One".into() } else { "Two".into() };
            }
            m.legends.push(legend(|l| l.legend_max_height = 100.0));
        }),
        "groups wrapped horizontal" => with(8, |m| {
            for i in 0..8 {
                series(m, i).series.series_group_name = if i < 3 { "One".into() } else { "Two".into() };
            }
            m.legends.push(legend(|l| {
                l.legend_orientation = Hor;
                l.legend_position = TopLeft;
                l.legend_max_width = 300.0;
            }));
        }),
        "groups invisible hidden" => with(4, |m| {
            groups(m, &[(0, "G"), (1, "G")]);
            series(m, 0).series.is_visible = false;
            series(m, 1).series.is_visible = false;
            m.legends.push(legend(|l| l.show_invisible_series = false));
        }),
        "horizontal multiline mixed" => with(3, |m| {
            series(m, 1).series.title = "B\nb".into();
            m.legends.push(legend(|l| {
                l.legend_orientation = Hor;
                l.legend_position = TopLeft;
            }));
        }),
        "horizontal wrapped line spacing" => one(4, |l| {
            l.legend_orientation = Hor;
            l.legend_position = TopLeft;
            l.legend_max_width = 150.0;
            l.legend_line_spacing = 5.0;
            l.legend_max_height = 500.0;
        }),
        "horizontal align right symbol right" => one(3, |l| {
            l.legend_orientation = Hor;
            l.legend_position = TopLeft;
            l.legend_item_alignment = HorizontalAlignment::Right;
            l.legend_symbol_placement = LegendSymbolPlacement::Right;
        }),
        "horizontal align center" => one(3, |l| {
            l.legend_orientation = Hor;
            l.legend_position = BottomCenter;
            l.legend_item_alignment = HorizontalAlignment::Center;
            l.legend_title = "Wide title for this one".into();
        }),
        "vertical multiline column" => with(4, |m| {
            series(m, 1).series.title = "B\nb\nbb".into();
            m.legends.push(legend(|l| l.legend_max_height = 70.0));
        }),
        "avail right outside 20" => one(20, |l| l.legend_placement = Outside),
        "avail right outside 20 x title" => with(20, |m| {
            m.axes.get_as_mut::<LinearAxis>(0).unwrap().title = "X axis title".into();
            m.title = "T".into();
            m.legends.push(legend(|l| l.legend_placement = Outside));
        }),
        "avail right outside 20 full" => one(20, |l| {
            l.legend_placement = Outside;
            l.allow_use_full_extent = true;
        }),
        "avail right inside 20" => one(20, |_| {}),
        "avail top outside 8 wide y" | "avail top outside 8 wide y full" => {
            let full = label.ends_with("full");
            with(8, |m| {
                let y = m.axes.get_as_mut::<LinearAxis>(1).unwrap();
                y.title = "Y axis with a title".into();
                y.string_format = "0.00000".into();
                m.legends.push(legend(|l| {
                    l.legend_placement = Outside;
                    l.legend_position = TopCenter;
                    l.legend_orientation = Hor;
                    l.allow_use_full_extent = full;
                }));
            })
        }
        "avail top inside 8" => one(8, |l| {
            l.legend_position = TopCenter;
            l.legend_orientation = Hor;
        }),
        "avail top and right outside" | "avail right and top outside" => {
            let top = legend(|l| {
                l.legend_placement = Outside;
                l.legend_position = TopCenter;
                l.legend_orientation = Hor;
            });
            let right = legend(|l| l.legend_placement = Outside);
            let top_first = label == "avail top and right outside";
            with(8, |m| {
                if top_first {
                    m.legends.push(top);
                    m.legends.push(right);
                } else {
                    m.legends.push(right);
                    m.legends.push(top);
                }
            })
        }
        "orientation after render" => one(2, |l| {
            l.legend_position = LeftMiddle;
            l.legend_orientation = Hor;
        }),
        "render twice 1" | "render twice 2" => one(3, |l| l.legend_placement = Outside),
        "ORDER all layers" => with(2, |m| {
            m.title = "Order".into();
            m.axes.get_as_mut::<LinearAxis>(0).unwrap().layer = AxisLayer::AboveSeries;
            m.annotations.push(TextAnnotation::new("above1", DataPoint::new(5.0, 5.0)));
            let mut a = TextAnnotation::new("belowaxes", DataPoint::new(5.0, 5.0));
            a.layer = AnnotationLayer::BelowAxes;
            m.annotations.push(a);
            let mut a = TextAnnotation::new("belowseries", DataPoint::new(5.0, 5.0));
            a.layer = AnnotationLayer::BelowSeries;
            m.annotations.push(a);
            let mut l = LineAnnotation::horizontal(3.0);
            l.text = "above2".into();
            m.annotations.push(l);
            m.legends.push(legend(|l| l.legend_placement = Outside));
            m.legends.push(legend(|l| l.legend_position = TopLeft));
            m.plot_area_background = PlotterColors::LIGHT_GRAY;
        }),
        "ORDER tool tips" => with(2, |m| {
            m.title = "Tips".into();
            m.title_tool_tip = "tt".into();
            series(m, 0).series.tool_tip = "s0".into();
            let mut a = TextAnnotation::new("a", DataPoint::new(5.0, 5.0));
            a.tool_tip = "a0".into();
            m.annotations.push(a);
            m.legends.push(legend(|l| l.tool_tip = "l0".into()));
        }),
        "CLIPS stacked" => {
            let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
            m.axes.push(LinearAxis::new(AxisPosition::Bottom));
            for (key, s, e) in [("a", 0.5, 1.0), ("b", 0.0, 0.45)] {
                let mut a = LinearAxis::new(AxisPosition::Left);
                a.key = key.into();
                a.start_position = s;
                a.end_position = e;
                m.axes.push(a);
            }
            for (key, y0, y1) in [("a", 0.0, 100.0), ("b", 5.0, 1.0), ("a", 50.0, 10.0)] {
                let mut s = StandInSeries::new("", vec![DataPoint::new(0.0, y0), DataPoint::new(10.0, y1)]);
                s.series.y_axis_key = key.into();
                m.series.push(s);
            }
            let mut a = TextAnnotation::new("ta", DataPoint::new(5.0, 50.0));
            a.y_axis_key = "a".into();
            m.annotations.push(a);
            let mut a = TextAnnotation::new("tb", DataPoint::new(5.0, 3.0));
            a.y_axis_key = "b".into();
            m.annotations.push(a);
            let mut l = LineAnnotation::horizontal(2.0);
            l.y_axis_key = "b".into();
            l.text = "lb".into();
            m.annotations.push(l);
            let mut l = LineAnnotation::horizontal(2.0);
            l.y_axis_key = "b".into();
            l.text = "lbnc".into();
            l.clip_by_x_axis = false;
            l.clip_by_y_axis = false;
            m.annotations.push(l);
            let mut a = TextAnnotation::new("tbnc", DataPoint::new(5.0, 3.0));
            a.y_axis_key = "b".into();
            a.clip_by_y_axis = false;
            m.annotations.push(a);
            m
        }
        "CLIPS invisible series" => with(2, |m| series(m, 1).series.is_visible = false),
        "CLIPS no series" => with(0, |m| {
            m.annotations.push(TextAnnotation::new("only", DataPoint::new(5.0, 5.0)));
        }),
        "SELECT everything selected" | "SELECT items" => with(2, |m| {
            m.selection_color = PlotterColors::MAGENTA;
            let mut t = TextAnnotation::new("T", DataPoint::new(2.0, 2.0));
            t.background = PlotterColors::LIGHT_YELLOW;
            m.annotations.push(t);
            let mut l = LineAnnotation::horizontal(5.0);
            l.text = "h".into();
            m.annotations.push(l);
            m.legends.push(Legend::default());
            if label == "SELECT everything selected" {
                series(m, 0).series.select();
            } else {
                let s = series(m, 0);
                s.series.selection_mode = crate::SelectionMode::Single;
                s.series.select_item(1);
            }
            m.annotations.get_mut(0).unwrap().common_mut().select();
            m.annotations.get_mut(1).unwrap().common_mut().select();
            m.legends.get_mut(0).unwrap().common_mut().select();
            m.axes.get_mut(0).unwrap().common_mut().select();
        }),
        _ => return None,
    })
}

/// Cases whose draw record differs on purpose (each is tested on its own below), and cases
/// whose clip rectangles follow the deliberate clipping difference (an unclipped side).
const DIFFERENT: &[&str] = &[
    // .NET cuts wrapped rows off (it measures the unwrapped height): `maximum_width_wraps_into_full_rows`.
    "maxwidth horizontal 8",
    "maxwidth horizontal 8 inside",
    "horizontal wrapped line spacing",
    "groups wrapped horizontal",
    // .NET keeps an empty row for a group whose series are all hidden: `a_group_of_hidden_series_takes_no_row`.
    "groups invisible hidden",
];

/// Cases compared up to a call (the rest differs on purpose: an unclipped side is clipped to
/// the plot bounds here, to the plot area in .NET).
const COMPARED_UP_TO: &[(&str, &str)] = &[("CLIPS stacked", "PushClip [L40.6 T15.2 W544.2 H351.4]")];

#[test]
fn every_observed_legend_case_is_reproduced() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for case in OBSERVED_LEGENDS {
        let Some(mut m) = legend_case(case.label) else {
            failures.push(format!("no builder for {}", case.label));
            continue;
        };
        let mut rc = RecordingRenderContext::new();
        m.update(true);
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, case.width, case.height));
        if case.label == "render twice 2" {
            rc.clear();
            m.render(&mut rc, PlotterRect::new(0.0, 0.0, case.width, case.height));
        }
        let different = DIFFERENT.contains(&case.label);
        if let Some((_, stop)) = COMPARED_UP_TO.iter().find(|(l, _)| *l == case.label) {
            let got = super::tests_support::table_lines(&rc.calls);
            let want: Vec<&str> = case.calls.split('\n').take_while(|l| l != stop).collect();
            assert!(want.len() > 10);
            assert_eq!(&got[..want.len()], &want[..], "{}", case.label);
            compared += 1;
            continue;
        }
        let mut f = compare_case(case, &m, &rc.calls, !different);
        if different {
            f.retain(|s| !s.contains("legend 0 area") && !s.contains("plot area") && !s.contains("plot-and-axis"));
        }
        failures.extend(f);
        compared += 1;
    }
    assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.join("\n"));
    assert!(compared >= 130, "compared {compared} cases");
}

#[test]
fn the_tool_tip_order_is_the_dotnet_librarys() {
    let mut m = legend_case("ORDER tool tips").unwrap();
    let mut rc = RecordingRenderContext::new();
    rc.record_tool_tips = true;
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let tips: Vec<&str> = rc.calls.iter().filter_map(|c| if let DrawCall::ToolTip(t) = c { Some(t.as_str()) } else { None }).filter(|t| !t.is_empty()).collect();
    assert_eq!(tips, ["s0", "a0", "tt", "l0", "s0"]);
}

#[test]
fn maximum_width_wraps_into_full_rows() {
    // Deliberate difference: .NET measures the unwrapped height and cuts the third and fourth
    // rows off; here the legend is as high as its rows. The item positions are .NET's.
    let mut m = legend_case("maxwidth horizontal 8 inside").unwrap();
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let l = m.get_legend_as::<Legend>("").unwrap();
    assert_eq!(l.legend_size().width, 250.0);
    assert!((l.legend_size().height - (16.0 + 3.0 * 14.4)).abs() < 1e-9, "{:?}", l.legend_size());
    let ys: Vec<f64> = l.layout().entries.iter().map(|e| e.y).collect();
    assert_eq!(ys.iter().filter(|y| **y == 0.0).count(), 3);
    let mut m = legend_case("maxwidth horizontal 8").unwrap();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let l = m.get_legend_as::<Legend>("").unwrap();
    assert!((l.legend_size().height - (16.0 + 4.0 * 14.4)).abs() < 1e-9, "{:?}", l.legend_size());
    assert!((m.plot_and_axis_area().top - (8.0 + l.legend_size().height + 8.0)).abs() < 1e-9);
}

#[test]
fn a_group_of_hidden_series_takes_no_row() {
    // Deliberate difference: .NET leaves an empty heading row for group G whose two series are
    // hidden (`show_invisible_series` off); here the legend lists Gamma and Delta only.
    let mut m = legend_case("groups invisible hidden").unwrap();
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let l = m.get_legend_as::<Legend>("").unwrap();
    assert!((l.legend_size().height - (16.0 + 2.0 * 14.4)).abs() < 1e-9);
    assert_eq!(l.layout().entries.len(), 2);
}

#[test]
fn a_legend_hit_answers_the_series_of_the_item() {
    let mut m = one(3, |_| {});
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    // RightTop inside: items at y 31.2 / 45.6 / 60, x 512.8 .. 568.8.
    let hits = m.hit_test(&HitTestArguments::new(ScreenPoint::new(540.0, 50.0), 0.0));
    assert_eq!(hits[0].element, crate::ElementRef::Legend(0));
    assert_eq!(hits[0].item, Some(1));
    let hits = m.hit_test(&HitTestArguments::new(ScreenPoint::new(507.0, 25.0), 0.0));
    assert_eq!(hits[0].element, crate::ElementRef::Legend(0));
    assert_eq!(hits[0].item, None);
    let l = m.get_legend_as::<Legend>("").unwrap();
    assert!(l.is_point_in_legend(ScreenPoint::new(507.0, 25.0)));
    assert!(!l.is_point_in_legend(ScreenPoint::new(500.0, 25.0)));
    assert_eq!(l.get_series_at(ScreenPoint::new(540.0, 64.0)), Some(2));
    assert_eq!(l.item_rectangles().len(), 3);
    // A hidden legend answers nothing.
    m.is_legend_visible = false;
    assert!(m.hit_test(&HitTestArguments::new(ScreenPoint::new(540.0, 50.0), 0.0)).is_empty());
}

#[test]
fn side_legends_are_vertical_without_rewriting_the_orientation() {
    let mut m = legend_case("orientation after render").unwrap();
    m.render(&mut RecordingRenderContext::new(), PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let l = m.get_legend_as::<Legend>("").unwrap();
    assert_eq!(l.legend_orientation, LegendOrientation::Horizontal, "the field keeps what was set (.NET rewrites it)");
    assert_eq!(l.layout().orientation, LegendOrientation::Vertical);
}

#[test]
fn a_legend_without_items_or_title_takes_no_space_and_draws_no_box() {
    let mut m = legend_case("no titled series no title").unwrap();
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    assert_eq!(m.plot_and_axis_area().width, 584.0);
    let legend_boxes = rc.calls.iter().filter(|c| matches!(c, DrawCall::Rectangle { edge_rendering_mode: crate::EdgeRenderingMode::PreferSharpness, stroke, .. } if *stroke == PlotterColors::UNDEFINED)).count();
    assert_eq!(legend_boxes, 0);
    assert_eq!(m.legends.get(0).unwrap().common().legend_size(), crate::PlotterSize::EMPTY);
}

#[test]
fn a_custom_legend_can_be_written_over_the_public_layout_helpers() {
    use std::any::Any;
    // A legend of an application's own that draws just a rectangle where a Legend would be.
    struct Boxed {
        legend: LegendBaseCommon,
    }
    impl LegendBase for Boxed {
        fn common(&self) -> &LegendBaseCommon {
            &self.legend
        }
        fn common_mut(&mut self) -> &mut LegendBaseCommon {
            &mut self.legend
        }
        fn as_any(&self) -> &dyn Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }
        fn render(&mut self, rc: &mut dyn crate::rendering::RenderContext, ctx: &crate::PlotContext<'_>, _series: &crate::ElementCollection<dyn crate::series::Series>) -> Result<(), crate::PlotterError> {
            let size = crate::PlotterSize::new(40.0, 20.0);
            let r = legend_layout::legend_rectangle(&self.legend, size, ctx.plot_area, ctx.plot_and_axis_area);
            rc.draw_rectangle(r, PlotterColors::RED, PlotterColors::UNDEFINED, 0.0, crate::EdgeRenderingMode::Automatic);
            Ok(())
        }
    }
    let mut m = base_model(1);
    m.legends.push(Boxed { legend: LegendBaseCommon { legend_position: LegendPosition::BottomLeft, ..Default::default() } });
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 600.0, 400.0));
    let red: Vec<PlotterRect> = rc.calls.iter().filter_map(|c| if let DrawCall::Rectangle { rectangle, fill, .. } = c { (*fill == PlotterColors::RED).then_some(*rectangle) } else { None }).collect();
    let pa = m.plot_area();
    assert_eq!(red, [PlotterRect::new(pa.left + 8.0, pa.bottom() - 8.0 - 20.0, 40.0, 20.0)]);
}
