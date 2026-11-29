//! Catalogue group `axis-extras`: extra gridlines, the zero crossing, tick styles, label angles, minor steps, label
//! formatters and string formats, the super-exponential format, fractions, filters, titles and axis lines, interval
//! length, the axis layer and cropped gridlines.

use std::f64::consts::PI;
use std::rc::Rc;

use codebrix_plotter::axes::{AxisCommon, AxisLayer, AxisPosition, LinearAxis, TickStyle};
use codebrix_plotter::series::{AreaSeries, LineSeries};
use codebrix_plotter::utilities::format_number;
use codebrix_plotter::{DataPoint, LineStyle, PlotModel, PlotterColor, PlotterColors, PlotterThickness};

use super::{as_in_the_catalogue, GalleryPage, PlotEntry};

/// The page.
pub const PAGE: GalleryPage = GalleryPage {
    slug: "axis-extras",
    title: "Axis extras",
    description: "The rest of the axis members: extra gridlines, zero crossing, tick styles, label angles, minor steps, formatters and formats, fractions, filters, titles, interval length, layer and cropped gridlines.",
    plots: &[
        PlotEntry { id: "axis-extra-gridlines", description: "ExtraGridlines with their own colour, style and thickness on both axes.", build: axis_extra_gridlines },
        PlotEntry { id: "axis-zero-crossing", description: "Both axes positioned at the zero crossing, with solid axis lines and crossing ticks.", build: axis_zero_crossing },
        PlotEntry { id: "axis-tick-styles", description: "Four bottom axes in tiers, one per TickStyle (Crossing, Inside, Outside, None), MajorTickSize=8.", build: axis_tick_styles },
        PlotEntry { id: "axis-label-angles", description: "Axis label angles: bottom 90, top 45, left -30.", build: axis_label_angles },
        PlotEntry { id: "axis-minor-steps", description: "Explicit minor steps with long minor ticks and dotted minor gridlines.", build: axis_minor_steps },
        PlotEntry { id: "axis-label-formatter", description: "LabelFormatter closures: \"<v> km\" on x, percent of v on y.", build: axis_label_formatter },
        PlotEntry { id: "axis-string-formats", description: "StringFormat on four axes: \"0.00\", \"P0\", \"0.0E+0\" (left tiers) and \"N0\" (bottom).", build: axis_string_formats },
        PlotEntry { id: "axis-super-exponential", description: "UseSuperExponentialFormat=true on a left axis spanning 0..5e7.", build: axis_super_exponential },
        PlotEntry { id: "axis-fractions", description: "FormatAsFractions with FractionUnit=pi and symbol π, major step pi/2.", build: axis_fractions },
        PlotEntry { id: "axis-filters", description: "Label filters: FilterMinValue=2 / FilterMaxValue=8 on x; FilterFunction hiding zero on y.", build: axis_filters },
        PlotEntry { id: "axis-title-axisline", description: "Axis titles at the start/end (TitlePosition), larger bold titles, distances, and solid navy axis lines.", build: axis_title_axisline },
        PlotEntry { id: "axis-interval-length", description: "IntervalLength=30 on x (denser ticks) and MaximumMajorIntervalCount=3 on y.", build: axis_interval_length },
        PlotEntry { id: "axis-layer-above", description: "Axis Layer=AboveSeries: gridlines and axes drawn over an opaque area series.", build: axis_layer_above },
        PlotEntry { id: "axis-crop-gridlines", description: "Two stacked sub-plots; CropGridlines=true keeps each pane's gridlines inside its own axis span.", build: axis_crop_gridlines },
    ],
};

fn titled(title: &str) -> PlotModel {
    PlotModel { title: title.into(), ..Default::default() }
}

fn keyed(position: AxisPosition, key: &str) -> LinearAxis {
    LinearAxis { axis: AxisCommon { position, key: key.into(), ..Default::default() }, ..Default::default() }
}

/// `for i in 0..=n: x = step*i; y = f(x)` as a line series.
fn line(n: usize, step: f64, f: impl Fn(f64) -> f64) -> LineSeries {
    LineSeries::from_points((0..=n).map(|i| {
        let x = step * i as f64;
        DataPoint::new(x, f(x))
    }))
}

fn on_axes(mut s: LineSeries, x: &str, y: &str) -> LineSeries {
    s.x_axis_key = x.into();
    s.y_axis_key = y.into();
    s
}

fn axis_extra_gridlines() -> PlotModel {
    let mut m = titled("Extra gridlines");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.extra_gridlines = vec![2.5, 7.5];
    x.extra_gridline_color = PlotterColors::RED;
    x.extra_gridline_style = LineStyle::Dash;
    x.extra_gridline_thickness = 2.0;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.extra_gridlines = vec![0.0];
    y.extra_gridline_color = PlotterColors::BLUE;
    m.axes.push(y);
    m.series.push(line(100, 0.1, f64::sin));
    as_in_the_catalogue(m)
}

fn axis_zero_crossing() -> PlotModel {
    let mut m = titled("Axes at the zero crossing");
    m.plot_area_border_thickness = PlotterThickness::uniform(0.0);
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.position_at_zero_crossing = true;
        a.axisline_style = LineStyle::Solid;
        a.tick_style = TickStyle::Crossing;
        m.axes.push(a);
    }
    m.series.push(LineSeries::from_points((0..=100).map(|i| {
        let x = -2.0 + 0.04 * i as f64;
        DataPoint::new(x, x * x * x - 2.0 * x)
    })));
    as_in_the_catalogue(m)
}

fn axis_tick_styles() -> PlotModel {
    let mut m = titled("Tick styles");
    for (k, (style, name)) in [(TickStyle::Crossing, "Crossing"), (TickStyle::Inside, "Inside"), (TickStyle::Outside, "Outside"), (TickStyle::None, "None")].into_iter().enumerate() {
        let mut a = keyed(AxisPosition::Bottom, &format!("b{k}"));
        a.position_tier = k as i32;
        a.minimum = 0.0;
        a.maximum = 10.0;
        a.tick_style = style;
        a.major_tick_size = 8.0;
        a.minor_tick_size = 4.0;
        a.title = format!("TickStyle.{name}");
        m.axes.push(a);
    }
    m.axes.push(keyed(AxisPosition::Left, "y"));
    m.series.push(on_axes(line(10, 1.0, |x| x), "b0", "y"));
    as_in_the_catalogue(m)
}

fn axis_label_angles() -> PlotModel {
    let mut m = titled("Label angles");
    let mut b = LinearAxis::new(AxisPosition::Bottom);
    b.angle = 90.0;
    b.title = "Angle 90".into();
    m.axes.push(b);
    let mut t = keyed(AxisPosition::Top, "top");
    t.angle = 45.0;
    t.title = "Angle 45".into();
    m.axes.push(t);
    let mut l = LinearAxis::new(AxisPosition::Left);
    l.angle = -30.0;
    l.title = "Angle -30".into();
    m.axes.push(l);
    m.series.push(LineSeries::from_points((0..=20).map(|i| DataPoint::new(1000.0 * i as f64, 50.0 * (i * i) as f64))));
    as_in_the_catalogue(m)
}

fn axis_minor_steps() -> PlotModel {
    let mut m = titled("Minor steps");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.minimum = 0.0;
    x.maximum = 5.0;
    x.major_step = 1.0;
    x.minor_step = 0.25;
    x.minor_tick_size = 6.0;
    x.major_tick_size = 10.0;
    x.major_gridline_style = LineStyle::Solid;
    x.minor_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.minimum = 0.0;
    y.maximum = 1.0;
    y.major_step = 0.2;
    y.minor_step = 0.05;
    y.minor_gridline_style = LineStyle::Dot;
    m.axes.push(y);
    m.series.push(line(50, 0.1, |x| x / 5.0));
    as_in_the_catalogue(m)
}

fn axis_label_formatter() -> PlotModel {
    let mut m = titled("Label formatter");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.label_formatter = Some(Rc::new(|v: f64| format!("{} km", format_number(v, "0").unwrap_or_default())));
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.label_formatter = Some(Rc::new(|v: f64| format!("{}%", format_number(100.0 * v, "0").unwrap_or_default())));
    m.axes.push(y);
    m.series.push(line(40, 5.0, |x| 1.0 - (-x / 60.0).exp()));
    as_in_the_catalogue(m)
}

fn axis_string_formats() -> PlotModel {
    let mut m = titled("String formats");
    let mut x = keyed(AxisPosition::Bottom, "x");
    x.minimum = 0.0;
    x.maximum = 1_000_000.0;
    x.string_format = "N0".into();
    x.title = "N0".into();
    m.axes.push(x);
    for (k, (key, maximum, format)) in [("a", 1.0, "0.00"), ("b", 1.0, "P0"), ("c", 100_000.0, "0.0E+0")].into_iter().enumerate() {
        let mut a = keyed(AxisPosition::Left, key);
        a.position_tier = k as i32;
        a.minimum = 0.0;
        a.maximum = maximum;
        a.string_format = format.into();
        a.title = format.into();
        m.axes.push(a);
    }
    m.series.push(on_axes(LineSeries::from_points((0..=20).map(|i| DataPoint::new(50_000.0 * i as f64, (i as f64 / 20.0).powi(2)))), "x", "a"));
    as_in_the_catalogue(m)
}

fn axis_super_exponential() -> PlotModel {
    let mut m = titled("Super-exponential format");
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.use_super_exponential_format = true;
    m.axes.push(y);
    m.series.push(LineSeries::from_points((0..=50).map(|i| DataPoint::new(i as f64, 20_000.0 * (i * i) as f64))));
    as_in_the_catalogue(m)
}

fn axis_fractions() -> PlotModel {
    let mut m = titled("Fractions of pi");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.minimum = 0.0;
    x.maximum = 2.0 * PI;
    x.major_step = PI / 2.0;
    x.minor_step = PI / 8.0;
    x.format_as_fractions = true;
    x.fraction_unit = PI;
    x.fraction_unit_symbol = "π".into();
    x.major_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..=100).map(|i| {
        let x = 2.0 * PI * i as f64 / 100.0;
        DataPoint::new(x, x.sin())
    })));
    as_in_the_catalogue(m)
}

fn axis_filters() -> PlotModel {
    let mut m = titled("Axis filters");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.filter_min_value = 2.0;
    x.filter_max_value = 8.0;
    x.major_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.filter_function = Some(Rc::new(|v: f64| v != 0.0));
    y.major_gridline_style = LineStyle::Dot;
    m.axes.push(y);
    m.series.push(line(100, 0.1, f64::sin));
    as_in_the_catalogue(m)
}

fn axis_title_axisline() -> PlotModel {
    let mut m = titled("Axis titles and axis lines");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.title = "title at start".into();
    x.title_position = 0.0;
    x.axis_title_distance = 10.0;
    x.title_font_size = 16.0;
    x.title_font_weight = 700.0;
    x.title_color = PlotterColors::DARK_RED;
    x.axisline_style = LineStyle::Solid;
    x.axisline_thickness = 2.0;
    x.axisline_color = PlotterColors::NAVY;
    x.axis_distance = 10.0;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.title = "title at end".into();
    y.title_position = 1.0;
    y.axis_title_distance = 20.0;
    y.axisline_style = LineStyle::Solid;
    y.axisline_thickness = 2.0;
    y.axisline_color = PlotterColors::NAVY;
    y.axis_tick_to_label_distance = 10.0;
    m.axes.push(y);
    m.series.push(line(10, 1.0, f64::sqrt));
    as_in_the_catalogue(m)
}

fn axis_interval_length() -> PlotModel {
    let mut m = titled("Interval length and interval count");
    let mut x = LinearAxis::new(AxisPosition::Bottom);
    x.interval_length = 30.0;
    x.major_gridline_style = LineStyle::Dot;
    m.axes.push(x);
    let mut y = LinearAxis::new(AxisPosition::Left);
    y.maximum_major_interval_count = 3.0;
    y.major_gridline_style = LineStyle::Dot;
    m.axes.push(y);
    m.series.push(line(100, 0.1, |x| 10.0 * x.sin()));
    as_in_the_catalogue(m)
}

fn axis_layer_above() -> PlotModel {
    let mut m = titled("Axes above the series");
    for position in [AxisPosition::Bottom, AxisPosition::Left] {
        let mut a = LinearAxis::new(position);
        a.layer = AxisLayer::AboveSeries;
        a.major_gridline_style = LineStyle::Solid;
        a.major_gridline_color = PlotterColor::from_argb(120, 255, 255, 255);
        m.axes.push(a);
    }
    let mut area = AreaSeries::from_points((0..=100).map(|i| {
        let x = 0.1 * i as f64;
        DataPoint::new(x, 2.0 + x.sin())
    }));
    area.color = PlotterColors::STEEL_BLUE;
    area.fill = PlotterColors::STEEL_BLUE;
    m.series.push(area);
    as_in_the_catalogue(m)
}

fn axis_crop_gridlines() -> PlotModel {
    let mut m = titled("Cropped gridlines");
    let mut x = keyed(AxisPosition::Bottom, "x");
    x.major_gridline_style = LineStyle::Solid;
    x.crop_gridlines = true;
    m.axes.push(x);
    for (key, start, end) in [("u", 0.55, 1.0), ("l", 0.0, 0.45)] {
        let mut a = keyed(AxisPosition::Left, key);
        a.start_position = start;
        a.end_position = end;
        a.major_gridline_style = LineStyle::Solid;
        a.crop_gridlines = true;
        m.axes.push(a);
    }
    m.series.push(on_axes(line(100, 0.1, f64::sin), "x", "u"));
    m.series.push(on_axes(line(100, 0.1, f64::cos), "x", "l"));
    as_in_the_catalogue(m)
}
