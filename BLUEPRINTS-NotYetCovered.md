# CodeBrix.WebPlatform.Plotter Blueprints: Not yet covered by a sample

This file lists the topics that no application in this repository demonstrates
yet, so a reader looking for one of them knows the gap is known rather than
hidden in another file. It holds no recipes. Where the Plotter's AGENT-README
documents a topic, the item names the section to read instead.

This file is one of the CodeBrix.WebPlatform.Plotter blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Related blueprints

- [BLUEPRINTS-Plotter-GettingStarted.md](BLUEPRINTS-Plotter-GettingStarted.md) - the crates, the fonts, PlotCanvas and the model these topics build on
- [BLUEPRINTS-Plotter-CustomElements.md](BLUEPRINTS-Plotter-CustomElements.md) - the series, axis and annotation of your own that the sample does write
- [BLUEPRINTS-Plotter-AnimationAndInteraction.md](BLUEPRINTS-Plotter-AnimationAndInteraction.md) - the animation, input and tracker features the sample does show
- [BLUEPRINTS-Plotter-Export.md](BLUEPRINTS-Plotter-Export.md) - the PNG and SVG downloads the sample does offer
- [BLUEPRINTS-Plotter-TestingPlots.md](BLUEPRINTS-Plotter-TestingPlots.md) - the self-test and the tests the sample has

---

## Not yet covered by a sample

**Looks and colours**

- A dark plot: a dark `background` with light `text_color` on the model, and a
  colour cycle of your own in `default_colors` (the AGENT-README section THE
  PLOT MODEL documents them).
- Making and deriving colours in code: `PlotterColor::parse`, `from_hsv`,
  `interpolate`, `change_opacity` and the other colour helpers (the
  AGENT-README section VALUE TYPES, COLOURS, PALETTES AND STYLES documents
  them).
- The colour a colour axis gives a value it cannot place
  (`invalid_number_color`), and a category colour axis that colours a scatter
  series (the AGENT-README section AXES documents both).
- Tool tips on plot elements (`tool_tip`, `title_tool_tip`) written into an
  SVG export with `write_tool_tips` (the AGENT-README section OUTPUT: PNG AND
  SVG documents it).

**Axes and the view**

- Limiting how far a user may zoom (`minimum_range`, `maximum_range`),
  switching pan or zoom off per axis (`is_pan_enabled`, `is_zoom_enabled`),
  and setting an axis' view range from code with `set_view_range` (the
  AGENT-README section AXES documents them).
- A category axis whose labels change with the data while the plot is shown.

**Elements of your own**

- A legend of your own, written on the `LegendBase` trait (the AGENT-README
  section WRITING A CUSTOM SERIES, AXIS OR ANNOTATION documents it).
- A bar series of your own that takes part in the shared bar layout through
  `BarLayoutParticipant` (the AGENT-README section THE BAR FAMILY documents
  it).
- A series of your own that takes part in data transitions and entrances
  (`animated_values`, `set_animated_values`, `entrance_values`; the
  AGENT-README section WHAT ANIMATES documents them).
- A rendering decorator of your own that wraps the context a plot is drawn
  into, and a render context of your own for another drawing target (the
  AGENT-README section RENDERING documents both).
- A font resolver: a `FontTextMeasurer::with_resolver` closure that maps the
  family names a plot asks for to registered fonts, given to a layer with
  `PlotLayer::with_measurer` (the AGENT-README section FONTS: FROM BYTES, NEVER
  FROM THE SYSTEM documents it).

**Canvases, views and input**

- Several plots side by side on one canvas, each with its own controller and
  keyboard focus (the AGENT-README section THE VIEW documents it;
  BLUEPRINTS-Plotter-TestingPlots.md shows `set_area` only inside a check).
- Layers of your own drawn below or above a plot in `PlotCanvas`
  (`layers_below`, `layers_above`), such as an Animation session behind the
  plot (the AGENT-README section THE VIEW documents them).
- Hosting a model your own way through the `PlotView` trait, outside the plot
  layer (the AGENT-README section THE VIEW documents it).
- A controller table of your own beyond one key: unbinding single gestures
  from the web table, binding a mouse gesture to a command of your own, and
  starting a manipulator from a command (the AGENT-README section INPUT: THE
  CONTROLLER, BINDINGS AND COMMANDS documents them;
  BLUEPRINTS-Plotter-AnimationAndInteraction.md binds one key).
- A zoom-rectangle look, a cursor handler or a clipboard handler of your own
  on the plot layer (the AGENT-README section THE VIEW documents them).

**Animation**

- Overriding the browser's reduced-motion setting for one plot
  (`set_reduced_motion_override`), jumping running animations to their ends
  (`finish_animations`), and hit-testing what is drawn in the middle of a
  transition (`with_drawn_values`) (the AGENT-README section ANIMATION
  documents them).
- A plot layer on a canvas of your own that follows the application's clock
  through `set_driven_clock` (the AGENT-README section ANIMATION documents
  it).

**Data, output and the application**

- A very long streaming window updated less often than it is drawn (the
  AGENT-README section LIVE DATA AND PERFORMANCE suggests it).
- Sending an exported PNG or SVG to the backend, for example to make a JPEG or
  PDF there (the AGENT-README section OUTPUT: PNG AND SVG describes the
  routes).
- Drawing or exporting a plot model outside the browser: an SVG document with
  real text metrics written by a native tool, or custom elements checked in a
  native `cargo test` with a recording context (the AGENT-README section
  COMPLETE EXAMPLES documents both).
- The program that drives the self-test page in a headless browser and
  answers its ACTION lines: the sample keeps it outside the repository.
- A plotting application split so that the plotter's code loads only on the
  pages that use it: the CodeBrix.WebPlatform repository's
  BLUEPRINTS-CodeSplittingAndLazyLoading.md shows the technique for a large
  add-in.
- Tests of the backend's controllers and hub through a web host, and tests of
  the build program: the CodeBrix.WebPlatform repository's testing blueprints
  show both for its own samples.
