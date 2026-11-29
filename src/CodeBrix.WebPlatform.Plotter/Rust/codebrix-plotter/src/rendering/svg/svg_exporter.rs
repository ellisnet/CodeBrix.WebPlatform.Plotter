//! `SvgExporter`: a whole plot as an SVG document (C# `CodeBrix.Plotter.SvgExporter`, the
//! dependency-free one).

use codebrix_webgpu_animation::text::FontRegistry;

use super::{SvgRenderContext, SvgTextMode};
use crate::rendering::{FontTextMeasurer, RenderContext};
use crate::{EdgeRenderingMode, PlotModel, PlotterColor, PlotterColors, PlotterRect};

/// Writes a plot model as an SVG document (C# `SvgExporter` of the root namespace): it updates
/// the model with its data (`update(true)`, as every C# exporter does), draws it into an
/// [`SvgRenderContext`] of `width` x `height` user units (CSS pixels) and returns the text.
///
/// ```
/// use codebrix_plotter::rendering::{FontTextMeasurer, SvgExporter};
/// # use codebrix_plotter::PlotModel;
/// # let fonts = codebrix_webgpu_animation::text::FontRegistry::new();
/// # let mut model = PlotModel::default();
/// let exporter = SvgExporter { text_measurer: Some(FontTextMeasurer::new(fonts.clone())), ..SvgExporter::new(800.0, 500.0) };
/// let svg: String = exporter.export_to_string(&mut model);
/// assert!(svg.contains("<svg"));
/// // model.get_last_plot_error() says what could not be drawn (no font, for example).
/// ```
///
/// ERRORS are the model's, as in C#: what could not be drawn (no font registered, a family the
/// registry lacks) is left out of the document and reported by `model.get_last_plot_error()`.
///
/// PLOT ANIMATIONS (`crate::animation`): the document shows every FINAL state - the axes at their
/// target ranges, the series' own values, a line wholly drawn - also while a live view of the same
/// model is in the middle of an animation, which goes on undisturbed (neither restarted nor
/// finished; see [`PlotModel::without_animations`]).
///
/// AFTERWARDS the model is laid out for the export's size: a view showing the same model should
/// rebuild (`invalidate_plot(false)` on its shared model) before it answers hit tests again - the
/// plot layer's [`export_svg`](crate::browser::export_svg) does that.
#[derive(Clone, Debug)]
pub struct SvgExporter {
    /// The document's width in user units (CSS pixels; C# `Width`, default 600).
    pub width: f64,
    /// The document's height in user units (CSS pixels; C# `Height`, default 400).
    pub height: f64,
    /// True (the default) for a document of its own, with an XML declaration (C# `IsDocument`);
    /// false for the `<svg>` element alone, to put inline into an HTML page.
    pub is_document: bool,
    /// What the text is measured with (C# `TextMeasurer`): use the live plot's measurer (the same
    /// font registry and resolver) so that the document's layout is the live plot's. `None` (the
    /// default): no fonts - text is left out and the model reports it.
    pub text_measurer: Option<FontTextMeasurer>,
    /// How text is written (no C# counterpart; default [`SvgTextMode::Text`]).
    pub text_mode: SvgTextMode,
    /// The background painted under the plot (no C# counterpart: C# paints the model's). `None`
    /// (the default): the model's `background`; an invisible colour: none (see-through).
    pub background: Option<PlotterColor>,
    /// The start of the ids the document defines (default `"plot"`; see
    /// [`SvgRenderContext::set_id_prefix`]).
    pub id_prefix: String,
    /// True (the default) to write the series' tool tips as `<title>` elements.
    pub write_tool_tips: bool,
}

impl Default for SvgExporter {
    fn default() -> SvgExporter {
        SvgExporter::new(600.0, 400.0)
    }
}

impl SvgExporter {
    /// An exporter for a document of `width` x `height` user units, with the other defaults.
    pub fn new(width: f64, height: f64) -> SvgExporter {
        SvgExporter { width, height, is_document: true, text_measurer: None, text_mode: SvgTextMode::Text, background: None, id_prefix: "plot".to_string(), write_tool_tips: true }
    }

    /// The render context this exporter draws with (its size, measurer, text mode, ids and tool
    /// tips), for a program that draws into it itself.
    pub fn create_render_context(&self) -> SvgRenderContext {
        let measurer = self.text_measurer.clone().unwrap_or_else(|| FontTextMeasurer::new(FontRegistry::new()));
        let mut rc = SvgRenderContext::new(self.width, self.height, measurer);
        rc.set_text_mode(self.text_mode);
        rc.set_id_prefix(&self.id_prefix);
        rc.set_write_tool_tips(self.write_tool_tips);
        rc
    }

    /// The model as an SVG document (C# `ExportToString(model)`).
    pub fn export_to_string(&self, model: &mut PlotModel) -> String {
        let mut rc = self.create_render_context();
        // The final state of every plot animation; a live view's running animation is left as it is.
        model.without_animations(|model| {
            model.update(true);
            let area = PlotterRect::new(0.0, 0.0, rc.size().width, rc.size().height);
            let background = self.background.unwrap_or(model.background);
            if background.is_visible() {
                rc.draw_rectangle(area, background, PlotterColors::UNDEFINED, 0.0, EdgeRenderingMode::PreferSharpness);
            }
            model.render(&mut rc, area);
        });
        rc.finish(self.is_document)
    }

    /// The model as the bytes of an SVG file (UTF-8; C# `Export(model, stream)`).
    pub fn export_to_bytes(&self, model: &mut PlotModel) -> Vec<u8> {
        self.export_to_string(model).into_bytes()
    }
}
