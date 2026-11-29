//! The reference catalogue's axis models (`CATALOGUE.md`, groups `axes-log`,
//! `axes-datetime`, `axes-timespan`) built with this crate's API and drawn into a recording
//! context, at the catalogue's 800 x 500 with "Roboto" as the default font. Each must draw without
//! error; where `OBSERVED.md` lists the .NET labels (log-y, log-log, datetime-days,
//! -hours, -months, -auto, timespan-default, -format) they are compared, the text measured with
//! the repo's Roboto test font (as .NET measured with Roboto) - skipped with a note when the font
//! is not there (a build from a vendor folder).

use std::f64::consts::PI;

use time::{Date, Duration, Month, PrimitiveDateTime, Time};

use super::{AxisPosition, DateTimeAxis, DateTimeIntervalType, LinearAxis, LogarithmicAxis, TimeSpanAxis};
use crate::rendering::{FontTextMeasurer, RecordingRenderContext, RenderContext};
use crate::series::LineSeries;
use crate::{DataPoint, EdgeRenderingMode, HorizontalAlignment, LineJoin, LineStyle, MarkerType, PlotModel, PlotterColor, PlotterImage, PlotterRect, PlotterSize, ScreenPoint, VerticalAlignment};

/// A recording context that measures text with a font registry (else as the recording does).
struct FontRecording {
    inner: RecordingRenderContext,
    fonts: Option<FontTextMeasurer>,
}

impl RenderContext for FontRecording {
    fn draw_ellipse(&mut self, e: PlotterRect, f: PlotterColor, s: PlotterColor, t: f64, m: EdgeRenderingMode) {
        self.inner.draw_ellipse(e, f, s, t, m);
    }
    fn draw_line(&mut self, p: &[ScreenPoint], s: PlotterColor, t: f64, m: EdgeRenderingMode, d: Option<&[f64]>, j: LineJoin) {
        self.inner.draw_line(p, s, t, m, d, j);
    }
    fn draw_line_segments(&mut self, p: &[ScreenPoint], s: PlotterColor, t: f64, m: EdgeRenderingMode, d: Option<&[f64]>, j: LineJoin) {
        self.inner.draw_line_segments(p, s, t, m, d, j);
    }
    fn draw_polygon(&mut self, p: &[ScreenPoint], f: PlotterColor, s: PlotterColor, t: f64, m: EdgeRenderingMode, d: Option<&[f64]>, j: LineJoin) {
        self.inner.draw_polygon(p, f, s, t, m, d, j);
    }
    fn draw_rectangle(&mut self, r: PlotterRect, f: PlotterColor, s: PlotterColor, t: f64, m: EdgeRenderingMode) {
        self.inner.draw_rectangle(r, f, s, t, m);
    }
    fn draw_text(&mut self, p: ScreenPoint, text: &str, fill: PlotterColor, family: Option<&str>, size: f64, weight: f64, rotation: f64, ha: HorizontalAlignment, va: VerticalAlignment, max_size: Option<PlotterSize>) {
        self.inner.draw_text(p, text, fill, family, size, weight, rotation, ha, va, max_size);
    }
    fn measure_text(&mut self, text: &str, family: Option<&str>, size: f64, weight: f64) -> PlotterSize {
        match &self.fonts {
            Some(m) => m.measure_text(text, family, size, weight).unwrap_or(PlotterSize::EMPTY),
            None => self.inner.measure_text(text, family, size, weight),
        }
    }
    fn draw_image(&mut self, s: &PlotterImage, sx: f64, sy: f64, sw: f64, sh: f64, dx: f64, dy: f64, dw: f64, dh: f64, o: f64, i: bool) {
        self.inner.draw_image(s, sx, sy, sw, sh, dx, dy, dw, dh, o, i);
    }
    fn push_clip(&mut self, r: PlotterRect) {
        self.inner.push_clip(r);
    }
    fn pop_clip(&mut self) {
        self.inner.pop_clip();
    }
    fn clip_count(&self) -> usize {
        self.inner.clip_count()
    }
}

fn roboto() -> Option<FontTextMeasurer> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../tests/CodeBrix.WebPlatform.Plotter.Tests/Fonts/Roboto/Roboto.ttf");
    let bytes = std::fs::read(path).ok()?;
    let fonts = codebrix_webgpu_animation::text::FontRegistry::new();
    fonts.register_font(bytes, Some("Roboto")).ok()?;
    Some(FontTextMeasurer::new(fonts))
}

fn day(y: i32, m: u8, d: u8) -> PrimitiveDateTime {
    PrimitiveDateTime::new(Date::from_calendar_date(y, Month::try_from(m).unwrap(), d).unwrap(), Time::MIDNIGHT)
}

fn at(y: i32, m: u8, d: u8, h: u8, mi: u8, s: u8) -> PrimitiveDateTime {
    PrimitiveDateTime::new(Date::from_calendar_date(y, Month::try_from(m).unwrap(), d).unwrap(), Time::from_hms(h, mi, s).unwrap())
}

fn add_months(t: PrimitiveDateTime, k: i32) -> PrimitiveDateTime {
    let m0 = t.year() * 12 + t.month() as i32 - 1 + k;
    day(m0.div_euclid(12), (m0.rem_euclid(12) + 1) as u8, t.day())
}

fn model(title: &str) -> PlotModel {
    PlotModel { title: title.into(), default_font: "Roboto".into(), ..Default::default() }
}

fn line(points: impl IntoIterator<Item = DataPoint>) -> LineSeries {
    LineSeries::from_points(points)
}

/// Every catalogue model of the three groups, by id.
fn catalogue() -> Vec<(&'static str, PlotModel)> {
    let mut out = Vec::new();
    {
        let mut m = model("Logarithmic y axis");
        m.axes.push(LinearAxis { axis: super::AxisCommon { position: AxisPosition::Bottom, title: "x".into(), ..Default::default() }, ..Default::default() });
        let mut y = LogarithmicAxis::new(AxisPosition::Left);
        y.title = "10^x".into();
        y.major_gridline_style = LineStyle::Solid;
        y.minor_gridline_style = LineStyle::Dot;
        m.axes.push(y);
        m.series.push(line((0..=50).map(|i| DataPoint::new(0.1 * i as f64, 10f64.powf(0.1 * i as f64)))));
        out.push(("log-y", m));
    }
    {
        let mut m = model("Log-log");
        for (p, t) in [(AxisPosition::Bottom, "x"), (AxisPosition::Left, "y")] {
            let mut a = LogarithmicAxis::new(p);
            a.title = t.into();
            a.major_gridline_style = LineStyle::Solid;
            a.minor_gridline_style = LineStyle::Dot;
            m.axes.push(a);
        }
        let xs: Vec<f64> = (0..=40).map(|i| 10f64.powf(-1.0 + 0.1 * i as f64)).collect();
        let mut a = line(xs.iter().map(|&x| DataPoint::new(x, 5.0 * x.powf(-0.5))));
        a.title = "5 x^-0.5".into();
        let mut b = line(xs.iter().map(|&x| DataPoint::new(x, 0.01 * x * x)));
        b.title = "0.01 x^2".into();
        m.series.push(a);
        m.series.push(b);
        out.push(("log-log", m));
    }
    {
        let mut m = model("Base 2");
        m.axes.push(LinearAxis::new(AxisPosition::Bottom));
        let mut y = LogarithmicAxis::with_base(AxisPosition::Left, 2.0);
        y.major_gridline_style = LineStyle::Solid;
        m.axes.push(y);
        let mut s = line((0..=10).map(|i| DataPoint::new(i as f64, 2f64.powi(i))));
        s.marker_type = MarkerType::Circle;
        m.series.push(s);
        out.push(("log-base2", m));
    }
    let date_model = |id: &'static str, title: &str, interval: DateTimeIntervalType, format: &str, angle: f64, points: Vec<DataPoint>, marker: Option<(MarkerType, f64)>, grid: bool| {
        let mut m = model(title);
        let mut x = DateTimeAxis::with_interval(AxisPosition::Bottom, interval, format);
        if grid {
            x.major_gridline_style = LineStyle::Solid;
        }
        x.angle = angle;
        m.axes.push(x);
        m.axes.push(LinearAxis::new(AxisPosition::Left));
        let mut s = line(points);
        if let Some((t, size)) = marker {
            s.marker_type = t;
            s.marker_size = size;
        }
        m.series.push(s);
        (id, m)
    };
    out.push(date_model("datetime-days", "Days", DateTimeIntervalType::Days, "MM-dd", 0.0, (0..30).map(|i| DateTimeAxis::create_data_point(day(2026, 1, 1) + Duration::days(i), 10.0 + 3.0 * (i as f64 / 4.0).sin())).collect(), Some((MarkerType::Circle, 2.0)), true));
    out.push(date_model("datetime-weeks", "Weeks", DateTimeIntervalType::Weeks, "yyyy-MM-dd", 0.0, (0..84).map(|i| DateTimeAxis::create_data_point(day(2026, 2, 2) + Duration::days(i), i as f64 + 8.0 * (i as f64 / 3.0).sin())).collect(), None, true));
    out.push(date_model("datetime-months", "Months", DateTimeIntervalType::Months, "yyyy-MM", -45.0, (0..24).map(|i| DateTimeAxis::create_data_point(add_months(day(2025, 1, 1), i), 50.0 + 20.0 * (2.0 * PI * i as f64 / 12.0).sin())).collect(), Some((MarkerType::Square, 3.0)), true));
    out.push(date_model("datetime-years", "Years (default format)", DateTimeIntervalType::Years, "", 0.0, (0..20).map(|i| DateTimeAxis::create_data_point(day(2006 + i, 1, 1), 100.0 * 1.05f64.powi(i))).collect(), None, false));
    out.push(date_model("datetime-hours", "Hours (default format)", DateTimeIntervalType::Hours, "", 0.0, (0..=48).map(|i| DateTimeAxis::create_data_point(day(2026, 3, 1) + Duration::hours(i), 15.0 + 8.0 * (2.0 * PI * (i as f64 - 9.0) / 24.0).sin())).collect(), None, false));
    out.push(date_model("datetime-minutes", "Minutes (default format)", DateTimeIntervalType::Minutes, "", 0.0, (0..=60).map(|i| DateTimeAxis::create_data_point(at(2026, 3, 1, 9, 0, 0) + Duration::minutes(2 * i), (i as f64 / 6.0).sin())).collect(), None, false));
    out.push(date_model("datetime-seconds", "Seconds (default format)", DateTimeIntervalType::Seconds, "", 0.0, (0..=60).map(|i| DateTimeAxis::create_data_point(at(2026, 3, 1, 12, 0, 0) + Duration::seconds(2 * i), (i as f64 / 5.0).cos())).collect(), None, false));
    out.push(date_model("datetime-auto", "Automatic interval and format", DateTimeIntervalType::Auto, "", 0.0, (0..=72).map(|i| DateTimeAxis::create_data_point(day(2026, 6, 10) + Duration::hours(i), 20.0 + 5.0 * (2.0 * PI * i as f64 / 24.0).sin() + 0.05 * i as f64)).collect(), None, false));
    {
        let mut m = model("Time span axis");
        m.subtitle = "StringFormat h:mm".into();
        let mut x = TimeSpanAxis::new(AxisPosition::Bottom);
        x.title = "Elapsed".into();
        x.string_format = "h:mm".into();
        x.major_gridline_style = LineStyle::Solid;
        m.axes.push(x);
        m.axes.push(LinearAxis::new(AxisPosition::Left));
        m.series.push(line((0..=120).map(|i| DataPoint::new(TimeSpanAxis::to_double(Duration::minutes(i)), (i as f64 / 10.0).sin()))));
        out.push(("timespan-format", m));
    }
    {
        let mut m = model("Time span axis (default format)");
        m.axes.push(TimeSpanAxis::new(AxisPosition::Bottom));
        m.axes.push(LinearAxis::new(AxisPosition::Left));
        m.series.push(line((0..=90).map(|i| DataPoint::new(i as f64, (-(i as f64) / 40.0).exp() * (i as f64 / 4.0).cos()))));
        out.push(("timespan-default", m));
    }
    out
}

/// The .NET labels of the first axis of the models `OBSERVED.md` lists (both axes for
/// log-log), at 800 x 500 with Roboto.
const OBSERVED_LABELS: &[(&str, usize, &[&str])] = &[
    ("log-y", 1, &["1", "10", "100", "1000", "10000", "100000"]),
    ("log-log", 0, &["0.1", "0.3", "1", "3", "10", "30", "100", "300", "1000"]),
    ("log-log", 1, &["0.0001", "0.001", "0.01", "0.1", "1", "10", "100", "1000", "10000"]),
    ("datetime-days", 0, &["01-03", "01-08", "01-13", "01-18", "01-23", "01-28"]),
    ("datetime-hours", 0, &["00:00", "08:00", "16:00", "00:00", "08:00", "16:00", "00:00"]),
    ("datetime-months", 0, &["2025-02", "2025-04", "2025-06", "2025-08", "2025-10", "2025-12", "2026-02", "2026-04", "2026-06", "2026-08", "2026-10", "2026-12"]),
    ("datetime-auto", 0, &["00:00", "08:00", "16:00", "00:00", "08:00", "16:00", "00:00", "08:00", "16:00", "00:00"]),
    ("timespan-default", 0, &["00:00:00", "00:00:10", "00:00:20", "00:00:30", "00:00:40", "00:00:50", "00:01:00", "00:01:10", "00:01:20", "00:01:30"]),
    ("timespan-format", 0, &["0:00", "0:15", "0:30", "0:45", "1:00", "1:15", "1:30", "1:45", "2:00"]),
];

#[test]
fn every_catalogue_axis_model_draws_and_its_labels_are_the_dotnet_ones() {
    let fonts = roboto();
    if fonts.is_none() {
        println!("NOTE: the repo's Roboto test font is not here; the models are drawn, the labels not compared");
    }
    let models = catalogue();
    assert_eq!(models.len(), 13);
    for (id, mut m) in models {
        m.update(true);
        let mut rc = FontRecording { inner: RecordingRenderContext::new(), fonts: fonts.clone() };
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        assert!(!rc.inner.texts().is_empty(), "{id} drew no text");
        if fonts.is_none() {
            continue;
        }
        for (oid, index, labels) in OBSERVED_LABELS {
            if *oid != id {
                continue;
            }
            let a = m.axes.get(*index).expect("axis");
            let (mut l, mut mj, mut mn) = (Vec::new(), Vec::new(), Vec::new());
            a.get_tick_values(&mut l, &mut mj, &mut mn);
            let ours: Vec<String> = l.iter().map(|v| a.format_value(*v)).collect();
            assert_eq!(ours, *labels, "{id} axis {index}");
            for text in labels.iter() {
                assert!(rc.inner.texts().contains(text), "{id}: label {text} not drawn");
            }
        }
    }
}
