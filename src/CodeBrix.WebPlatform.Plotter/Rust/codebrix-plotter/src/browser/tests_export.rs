//! Host tests of exporting a layer's plot (the SVG route; the PNG route needs a GPU and is proven
//! by the PlotterDemo self-test in Chrome).

use codebrix_webgpu_animation::text::FontRegistry;

use super::{export_svg, PlotLayer};
use crate::axes::{AxisPosition, LinearAxis};
use crate::rendering::SvgExporter;
use crate::series::LineSeries;
use crate::{DataPoint, PlotModel, PlotterRect, SharedPlotModel};

fn layer() -> (PlotLayer, SharedPlotModel) {
    let mut m = PlotModel::default();
    m.axes.push(LinearAxis::new(AxisPosition::Bottom));
    m.axes.push(LinearAxis::new(AxisPosition::Left));
    m.series.push(LineSeries::from_points((0..10).map(|i| DataPoint::new(i as f64, i as f64))));
    let model = SharedPlotModel::new(m);
    let layer = PlotLayer::new(model.clone(), FontRegistry::new());
    layer.set_area(Some(PlotterRect::new(10.0, 20.0, 640.0, 360.0)));
    (layer, model)
}

#[test]
fn a_layers_plot_exports_at_the_layers_size_and_the_layer_rebuilds_afterwards() {
    let (layer, model) = layer();
    assert!(layer.build_scenes(800.0, 600.0, 1.0));
    assert!(!model.is_invalidated());
    let doc = export_svg(&layer, &SvgExporter::new(0.0, 0.0)).unwrap();
    assert!(doc.contains("width=\"640\" height=\"360\""), "{}", &doc[..200]);
    assert!(model.is_invalidated(), "the layer lays the model out at its own size again");
    let doc = export_svg(&layer, &SvgExporter::new(300.0, 0.0)).unwrap();
    assert!(doc.contains("width=\"300\" height=\"360\""));
    // A model borrowed elsewhere is an error, not a panic.
    let _held = model.borrow_mut();
    assert!(export_svg(&layer, &SvgExporter::new(10.0, 10.0)).is_err());
}
