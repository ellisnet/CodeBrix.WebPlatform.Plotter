//! The catalogue models of group `polar-and-plot-types` (`CATALOGUE.md`), built with
//! this crate through [`catalogue_model`] (the demo mirrors it) and rendered without error.

use super::tests_observed_polar::{polar_basic, polar_full, polar_half, polar_radians, shapes};
use crate::rendering::RecordingRenderContext;
use crate::{PlotModel, PlotType, PlotterRect};

/// The ids of the group, in catalogue order.
pub(crate) const POLAR_CATALOGUE_IDS: [&str; 7] = ["polar-basic", "polar-half", "polar-radians", "polar-fullplotarea", "polar-fullplotarea-shifted", "plottype-cartesian", "plottype-xy"];

/// The catalogue model of an id of group `polar-and-plot-types`, as the catalogue defines it
/// (polar points are `(magnitude, angle)`; the radians spiral, a C# `FunctionSeries`, is the line
/// of its points).
pub(crate) fn catalogue_model(id: &str) -> Option<PlotModel> {
    Some(match id {
        "polar-basic" => polar_basic(),
        "polar-half" => polar_half(),
        "polar-radians" => polar_radians(),
        "polar-fullplotarea" => polar_full(false),
        "polar-fullplotarea-shifted" => polar_full(true),
        "plottype-cartesian" => shapes("Cartesian (equal scales)", PlotType::Cartesian),
        "plottype-xy" => shapes("XY (independent scales)", PlotType::XY),
        _ => return None,
    })
}

#[test]
fn every_polar_catalogue_model_renders_without_error() {
    for id in POLAR_CATALOGUE_IDS {
        let mut m = catalogue_model(id).expect(id);
        m.update(true);
        let mut rc = RecordingRenderContext::new();
        m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
        assert!(m.get_last_plot_error().is_none(), "{id}: {:?}", m.get_last_plot_error());
        assert!(rc.calls.len() > 10, "{id} drew {} calls", rc.calls.len());
    }
    assert!(catalogue_model("polar-unknown").is_none());
}

#[test]
fn a_cartesian_plot_keeps_the_circle_round() {
    // Observed (800x500): both axes at the same |scale| (the smaller one).
    let mut m = catalogue_model("plottype-cartesian").expect("model");
    m.update(true);
    let mut rc = RecordingRenderContext::new();
    m.render(&mut rc, PlotterRect::new(0.0, 0.0, 800.0, 500.0));
    let (x, y) = (m.axes[0].common().scale(), m.axes[1].common().scale());
    assert!((x.abs() - y.abs()).abs() < 1e-9, "{x} {y}");
}
