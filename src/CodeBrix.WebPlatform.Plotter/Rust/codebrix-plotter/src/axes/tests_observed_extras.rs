//! The observed .NET axis-extras cases: extra gridlines, gridline styles, tick
//! styles, axis lines and distances, titles (unit, position, clipping, fonts), label angles, the
//! zero-crossing position, cropped gridlines, filters, fraction and super-exponential labels,
//! label formatters and number formats, steps, tiers, invisible axes, layers, margins - each
//! model rendered and compared with the .NET draw record call for call (numbers to 1e-9).

use super::tests_extras_support::compare;
use super::tests_observed_extras_data::OBSERVED_AXIS_EXTRAS;

/// Cases left out, with the reason (each one a deliberate difference listed in the report).
const SKIPPED: &[(&str, &str)] = &[];

#[test]
fn the_axis_extras_draw_as_the_dotnet_library_draws_them() {
    let mut failures = Vec::new();
    let mut checked = 0;
    for case in OBSERVED_AXIS_EXTRAS {
        let id = case.spec.split(" | ").next().unwrap_or("");
        if SKIPPED.iter().any(|(s, _)| *s == id) {
            continue;
        }
        checked += 1;
        let diffs = compare(case);
        if !diffs.is_empty() {
            failures.push(format!("{id}:\n  {}", diffs.join("\n  ")));
        }
    }
    assert!(failures.is_empty(), "{} of {checked} cases differ:\n{}", failures.len(), failures.join("\n"));
}
