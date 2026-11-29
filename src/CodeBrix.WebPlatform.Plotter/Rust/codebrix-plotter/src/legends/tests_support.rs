//! Test support shared by the legend and annotation tests: the observed-case
//! table type, the draw-call formatter in the observation program's format, and a stand-in
//! series that draws its line and legend symbol exactly as the .NET `LineSeries` does (so these
//! tests do not depend on the line series work in progress).

use std::any::Any;

use crate::axes::{AxisPosition, LinearAxis};
use crate::model::PlotContext;
use crate::rendering::{DrawCall, RenderContext};
use crate::series::{DefaultValueCycle, Series, SeriesCommon};
use crate::utilities::format_number;
use crate::{DataPoint, LineJoin, PlotModel, PlotterColor, PlotterColors, PlotterError, PlotterRect, PlotterSize, ScreenPoint};

/// One observed .NET case.
pub(crate) struct ObservedCase {
    pub label: &'static str,
    pub width: f64,
    pub height: f64,
    pub plot_area: [f64; 4],
    pub plot_and_axis_area: [f64; 4],
    pub legend_areas: &'static [[f64; 4]],
    pub calls: &'static str,
}

/// The abbreviations the generator applied (same table, same order).
const ABBREVIATIONS: &[(&str, &str)] = &[
    (" fill=#FF000000 font=Segoe UI size=12 weight=400 rot=0 ", " ~T "),
    (" fill=#00000000 stroke=#00000000 t=1 PreferSharpness", " ~LB"),
    (" t=2 Automatic solid Miter", " ~SY"),
    (" t=2 Automatic solid Bevel", " ~SE"),
    (" fill=#00000000 stroke=#00000000 t=0 Automatic", " ~TB"),
    (" fill=#FF000000 font=Segoe UI size=12 weight=700 rot=0 ", " ~B "),
];

fn f4(v: f64) -> String {
    format_number(v, "0.####").unwrap_or_else(|_| v.to_string())
}

fn hex(c: PlotterColor) -> String {
    format!("#{:02X}{:02X}{:02X}{:02X}", c.a, c.r, c.g, c.b)
}

fn pts(p: &[ScreenPoint]) -> String {
    let mut s = p.iter().take(12).map(|q| format!("({},{})", f4(q.x), f4(q.y))).collect::<Vec<_>>().join(" ");
    if p.len() > 12 {
        s.push_str(&format!(" ...{}", p.len()));
    }
    s
}

fn rect(r: &PlotterRect) -> String {
    format!("[L{} T{} W{} H{}]", f4(r.left), f4(r.top), f4(r.width), f4(r.height))
}

fn dash(d: &Option<Vec<f64>>) -> String {
    match d {
        None => "solid".to_string(),
        Some(d) => format!("dash[{}]", d.iter().map(|v| f4(*v)).collect::<Vec<_>>().join(",")),
    }
}

/// A recorded call in the observation program's format, abbreviated.
pub(crate) fn format_call(c: &DrawCall) -> String {
    let s = match c {
        DrawCall::Line { points, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("Line {} stroke={} t={} {:?} {} {:?}", pts(points), hex(*stroke), f4(*thickness), edge_rendering_mode, dash(dash_array), line_join)
        }
        DrawCall::LineSegments { points, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("LineSegments n={} {} stroke={} t={} {:?} {} {:?}", points.len(), pts(points), hex(*stroke), f4(*thickness), edge_rendering_mode, dash(dash_array), line_join)
        }
        DrawCall::Polygon { points, fill, stroke, thickness, edge_rendering_mode, dash_array, line_join } => {
            format!("Polygon {} fill={} stroke={} t={} {:?} {} {:?}", pts(points), hex(*fill), hex(*stroke), f4(*thickness), edge_rendering_mode, dash(dash_array), line_join)
        }
        DrawCall::Rectangle { rectangle, fill, stroke, thickness, edge_rendering_mode } => {
            format!("Rectangle {} fill={} stroke={} t={} {:?}", rect(rectangle), hex(*fill), hex(*stroke), f4(*thickness), edge_rendering_mode)
        }
        DrawCall::Text { position, text, fill, font_family, font_size, font_weight, rotation, horizontal_alignment, vertical_alignment, max_size } => {
            let max = match max_size {
                None => "none".to_string(),
                Some(PlotterSize { width, height }) => format!("{}x{}", f4(*width), if *height == f64::MAX { "MAX".to_string() } else { f4(*height) }),
            };
            format!(
                "Text '{}' at ({},{}) fill={} font={} size={} weight={} rot={} {:?}/{:?} max={}",
                text.replace('\n', "\\n"),
                f4(position.x),
                f4(position.y),
                hex(*fill),
                font_family.as_deref().unwrap_or("null"),
                f4(*font_size),
                f4(*font_weight),
                f4(*rotation),
                horizontal_alignment,
                vertical_alignment,
                max
            )
        }
        DrawCall::PushClip(r) => format!("PushClip {}", rect(r)),
        DrawCall::PopClip => "PopClip".to_string(),
        DrawCall::CleanUp => "CleanUp".to_string(),
        DrawCall::ToolTip(t) => format!("ToolTip '{t}'"),
        other => format!("{other:?}"),
    };
    let mut s = s;
    for (a, b) in ABBREVIATIONS {
        s = s.replace(a, b);
    }
    s
}

/// True for an axis tick / gridline batch or a numeric tick label (left out of the tables).
pub(crate) fn is_axis_call(c: &DrawCall) -> bool {
    match c {
        DrawCall::LineSegments { .. } => true,
        DrawCall::Text { text, rotation, max_size, horizontal_alignment, vertical_alignment, .. } => {
            use crate::{HorizontalAlignment as H, VerticalAlignment as V};
            let numeric = !text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit() || ch == '.' || ch == '-') && !text.starts_with('.');
            let align = matches!((horizontal_alignment, vertical_alignment), (H::Center, V::Top) | (H::Right, V::Middle) | (H::Left, V::Middle) | (H::Center, V::Bottom));
            numeric && *rotation == 0.0 && max_size.is_none() && align
        }
        _ => false,
    }
}

/// The calls of a recording as the tables hold them.
pub(crate) fn table_lines(calls: &[DrawCall]) -> Vec<String> {
    calls.iter().filter(|c| !is_axis_call(c)).map(format_call).collect()
}

/// Compares a rendered model with an observed case; returns the differences.
pub(crate) fn compare_case(case: &ObservedCase, m: &PlotModel, calls: &[DrawCall], check_calls: bool) -> Vec<String> {
    let mut out = Vec::new();
    let near = |a: [f64; 4], r: PlotterRect| (a[0] - r.left).abs() < 1e-6 && (a[1] - r.top).abs() < 1e-6 && (a[2] - r.width).abs() < 1e-6 && (a[3] - r.height).abs() < 1e-6;
    if !near(case.plot_area, m.plot_area()) {
        out.push(format!("{}: plot area {:?}, .NET {:?}", case.label, m.plot_area(), case.plot_area));
    }
    if !near(case.plot_and_axis_area, m.plot_and_axis_area()) {
        out.push(format!("{}: plot-and-axis area {:?}, .NET {:?}", case.label, m.plot_and_axis_area(), case.plot_and_axis_area));
    }
    for (i, want) in case.legend_areas.iter().enumerate() {
        let Some(l) = m.legends.get(i) else { continue };
        let c = l.common();
        if !c.is_legend_visible || !m.is_legend_visible {
            continue;
        }
        if !near(*want, c.legend_area()) {
            out.push(format!("{}: legend {i} area {:?}, .NET {:?}", case.label, c.legend_area(), want));
        }
    }
    if check_calls {
        let got = table_lines(calls);
        let want: Vec<&str> = case.calls.split('\n').filter(|l| !l.is_empty() && !l.starts_with("ToolTip")).collect();
        let n = got.len().max(want.len());
        for i in 0..n {
            let g = got.get(i).map(String::as_str).unwrap_or("<nothing>");
            let w = want.get(i).copied().unwrap_or("<nothing>");
            if g != w {
                out.push(format!("{} call {i}:\n   got  {g}\n   .NET {w}", case.label));
                break;
            }
        }
    }
    out
}

/// A series that draws as the .NET `LineSeries` with default settings does: its points as one
/// polyline (thickness 2, Bevel, the cycle's dash style), its legend symbol as a line across the middle of the symbol box
/// (thickness 2, Miter), in its actual colour - the selection colour while selected.
#[derive(Clone, Debug)]
pub(crate) struct StandInSeries {
    pub series: SeriesCommon,
    pub points: Vec<DataPoint>,
    pub color: PlotterColor,
    actual: PlotterColor,
    style: crate::LineStyle,
}

impl StandInSeries {
    pub(crate) fn new(title: &str, points: Vec<DataPoint>) -> StandInSeries {
        StandInSeries { series: SeriesCommon { title: title.into(), ..Default::default() }, points, color: PlotterColors::AUTOMATIC, actual: PlotterColors::UNDEFINED, style: crate::LineStyle::Solid }
    }
}

impl Series for StandInSeries {
    fn common(&self) -> &SeriesCommon {
        &self.series
    }
    fn common_mut(&mut self) -> &mut SeriesCommon {
        &mut self.series
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn update_max_min(&mut self) {
        let StandInSeries { series, points, .. } = self;
        series.set_data_extent_from_points(points.iter());
    }
    fn set_default_values(&mut self, cycle: &mut DefaultValueCycle<'_>) {
        self.actual = if self.color.is_automatic() { cycle.next_color() } else { self.color };
        self.style = cycle.current_line_style();
    }
    fn render(&mut self, rc: &mut dyn RenderContext, ctx: &PlotContext<'_>) -> Result<(), PlotterError> {
        let (Some(x), Some(y)) = (ctx.axis(self.series.x_axis_index()), ctx.axis(self.series.y_axis_index())) else { return Ok(()) };
        let pts: Vec<ScreenPoint> = self.points.iter().map(|p| x.transform_xy(p.x, p.y, y)).collect();
        let color = self.series.element.selectable_color(self.actual, &ctx.defaults);
        rc.draw_line(&pts, color, 2.0, self.series.element.edge_rendering_mode, self.style.dash_array(), LineJoin::Bevel);
        Ok(())
    }
    fn render_legend(&self, rc: &mut dyn RenderContext, legend_box: PlotterRect, ctx: &PlotContext<'_>) {
        let yc = legend_box.center().y;
        let color = self.series.element.selectable_color(self.actual, &ctx.defaults);
        rc.draw_line(&[ScreenPoint::new(legend_box.left, yc), ScreenPoint::new(legend_box.right(), yc)], color, 2.0, self.series.element.edge_rendering_mode, self.style.dash_array(), LineJoin::Miter);
    }
}

/// The observation program's `LBase(n)`: a bottom and a left linear axis and `n` stand-in
/// series titled Alpha, Beta, ... ("S8", "S9", ... after eight) through (0,0), (5,5(k+1)),
/// (10,10(k+1)); the model's default font "Segoe UI" (the .NET default the records name).
pub(crate) fn base_model(n: usize) -> PlotModel {
    const T: [&str; 8] = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta", "Theta"];
    let mut m = PlotModel { default_font: "Segoe UI".into(), ..Default::default() };
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    for k in 0..n {
        let title = T.get(k).map(|t| t.to_string()).unwrap_or_else(|| format!("S{k}"));
        let pts = [0.0, 5.0, 10.0].iter().map(|&i| DataPoint::new(i, (k as f64 + 1.0) * i)).collect();
        m.series.push(StandInSeries::new(&title, pts));
    }
    m
}
