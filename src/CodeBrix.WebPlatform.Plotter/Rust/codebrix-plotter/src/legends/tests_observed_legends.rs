//! Generated from the .NET library's draw records
//! (`out_legend*.txt, out_order.txt, out_clips.txt, out_select.txt`): one line per draw call as the observation
//! program printed it (measurements, tool tips and axis ticks / labels left out; a title's clip height written MAX;
//! the abbreviations of `tests_support::ABBREVIATIONS`), one call per line,
//! and the observed areas. Do not edit by hand.

use crate::legends::tests_support::ObservedCase;

pub(super) const OBSERVED_LEGENDS: &[ObservedCase] = &[
    ObservedCase {
        label: r#"pos TopLeft Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W72 H59.2] ~LB
PushClip [L41.4 T23.2 W72 H59.2]
Text 'Alpha' at (69.4,31.2) ~T Left/Top max=36x14.4
Line (49.4,38.4) (65.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,45.6) ~T Left/Top max=36x14.4
Line (49.4,52.8) (65.4,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (69.4,60) ~T Left/Top max=36x14.4
Line (49.4,67.2) (65.4,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopCenter Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[273.09999999999997, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L273.1 T23.2 W72 H59.2] ~LB
PushClip [L273.1 T23.2 W72 H59.2]
Text 'Alpha' at (301.1,31.2) ~T Left/Top max=36x14.4
Line (281.1,38.4) (297.1,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (301.1,45.6) ~T Left/Top max=36x14.4
Line (281.1,52.8) (297.1,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (301.1,60) ~T Left/Top max=36x14.4
Line (281.1,67.2) (297.1,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopRight Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomLeft Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 299.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T299.4 W72 H59.2] ~LB
PushClip [L41.4 T299.4 W72 H59.2]
Text 'Alpha' at (69.4,307.4) ~T Left/Top max=36x14.4
Line (49.4,314.6) (65.4,314.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,321.8) ~T Left/Top max=36x14.4
Line (49.4,329) (65.4,329) stroke=#FFC88D00 ~SY
Text 'Gamma' at (69.4,336.2) ~T Left/Top max=36x14.4
Line (49.4,343.4) (65.4,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomCenter Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[273.09999999999997, 299.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L273.1 T299.4 W72 H59.2] ~LB
PushClip [L273.1 T299.4 W72 H59.2]
Text 'Alpha' at (301.1,307.4) ~T Left/Top max=36x14.4
Line (281.1,314.6) (297.1,314.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (301.1,321.8) ~T Left/Top max=36x14.4
Line (281.1,329) (297.1,329) stroke=#FFC88D00 ~SY
Text 'Gamma' at (301.1,336.2) ~T Left/Top max=36x14.4
Line (281.1,343.4) (297.1,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomRight Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 299.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T299.4 W72 H59.2] ~LB
PushClip [L504.8 T299.4 W72 H59.2]
Text 'Alpha' at (532.8,307.4) ~T Left/Top max=36x14.4
Line (512.8,314.6) (528.8,314.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,321.8) ~T Left/Top max=36x14.4
Line (512.8,329) (528.8,329) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,336.2) ~T Left/Top max=36x14.4
Line (512.8,343.4) (528.8,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftTop Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W72 H59.2] ~LB
PushClip [L41.4 T23.2 W72 H59.2]
Text 'Alpha' at (69.4,31.2) ~T Left/Top max=36x14.4
Line (49.4,38.4) (65.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,45.6) ~T Left/Top max=36x14.4
Line (49.4,52.8) (65.4,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (69.4,60) ~T Left/Top max=36x14.4
Line (49.4,67.2) (65.4,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftMiddle Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 161.3, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T161.3 W72 H59.2] ~LB
PushClip [L41.4 T161.3 W72 H59.2]
Text 'Alpha' at (69.4,169.3) ~T Left/Top max=36x14.4
Line (49.4,176.5) (65.4,176.5) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,183.7) ~T Left/Top max=36x14.4
Line (49.4,190.9) (65.4,190.9) stroke=#FFC88D00 ~SY
Text 'Gamma' at (69.4,198.1) ~T Left/Top max=36x14.4
Line (49.4,205.3) (65.4,205.3) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftBottom Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 299.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T299.4 W72 H59.2] ~LB
PushClip [L41.4 T299.4 W72 H59.2]
Text 'Alpha' at (69.4,307.4) ~T Left/Top max=36x14.4
Line (49.4,314.6) (65.4,314.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,321.8) ~T Left/Top max=36x14.4
Line (49.4,329) (65.4,329) stroke=#FFC88D00 ~SY
Text 'Gamma' at (69.4,336.2) ~T Left/Top max=36x14.4
Line (49.4,343.4) (65.4,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightTop Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightMiddle Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 161.3, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T161.3 W72 H59.2] ~LB
PushClip [L504.8 T161.3 W72 H59.2]
Text 'Alpha' at (532.8,169.3) ~T Left/Top max=36x14.4
Line (512.8,176.5) (528.8,176.5) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,183.7) ~T Left/Top max=36x14.4
Line (512.8,190.9) (528.8,190.9) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,198.1) ~T Left/Top max=36x14.4
Line (512.8,205.3) (528.8,205.3) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightBottom Inside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 299.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T299.4 W72 H59.2] ~LB
PushClip [L504.8 T299.4 W72 H59.2]
Text 'Alpha' at (532.8,307.4) ~T Left/Top max=36x14.4
Line (512.8,314.6) (528.8,314.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,321.8) ~T Left/Top max=36x14.4
Line (512.8,329) (528.8,329) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,336.2) ~T Left/Top max=36x14.4
Line (512.8,343.4) (528.8,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopLeft Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W224.8 H30.4] ~LB
PushClip [L41.4 T23.2 W224.8 H30.4]
Text 'Alpha' at (69.4,31.2) ~T Left/Top max=188.8x14.4
Line (49.4,38.4) (65.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (149.4,31.2) ~T Left/Top max=108.8x14.4
Line (129.4,38.4) (145.4,38.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (222.2,31.2) ~T Left/Top max=36x14.4
Line (202.2,38.4) (218.2,38.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopCenter Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[196.69999999999996, 23.2, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L196.7 T23.2 W224.8 H30.4] ~LB
PushClip [L196.7 T23.2 W224.8 H30.4]
Text 'Alpha' at (224.7,31.2) ~T Left/Top max=188.8x14.4
Line (204.7,38.4) (220.7,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (304.7,31.2) ~T Left/Top max=108.8x14.4
Line (284.7,38.4) (300.7,38.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (377.5,31.2) ~T Left/Top max=36x14.4
Line (357.5,38.4) (373.5,38.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopRight Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[351.99999999999994, 23.2, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L352 T23.2 W224.8 H30.4] ~LB
PushClip [L352 T23.2 W224.8 H30.4]
Text 'Alpha' at (380,31.2) ~T Left/Top max=188.8x14.4
Line (360,38.4) (376,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (460,31.2) ~T Left/Top max=108.8x14.4
Line (440,38.4) (456,38.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomLeft Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 328.20000000000005, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T328.2 W224.8 H30.4] ~LB
PushClip [L41.4 T328.2 W224.8 H30.4]
Text 'Alpha' at (69.4,336.2) ~T Left/Top max=188.8x14.4
Line (49.4,343.4) (65.4,343.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (149.4,336.2) ~T Left/Top max=108.8x14.4
Line (129.4,343.4) (145.4,343.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (222.2,336.2) ~T Left/Top max=36x14.4
Line (202.2,343.4) (218.2,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomCenter Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[196.69999999999996, 328.20000000000005, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L196.7 T328.2 W224.8 H30.4] ~LB
PushClip [L196.7 T328.2 W224.8 H30.4]
Text 'Alpha' at (224.7,336.2) ~T Left/Top max=188.8x14.4
Line (204.7,343.4) (220.7,343.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (304.7,336.2) ~T Left/Top max=108.8x14.4
Line (284.7,343.4) (300.7,343.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (377.5,336.2) ~T Left/Top max=36x14.4
Line (357.5,343.4) (373.5,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomRight Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[351.99999999999994, 328.20000000000005, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L352 T328.2 W224.8 H30.4] ~LB
PushClip [L352 T328.2 W224.8 H30.4]
Text 'Alpha' at (380,336.2) ~T Left/Top max=188.8x14.4
Line (360,343.4) (376,343.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (460,336.2) ~T Left/Top max=108.8x14.4
Line (440,343.4) (456,343.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,336.2) ~T Left/Top max=36x14.4
Line (512.8,343.4) (528.8,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftTop Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W72 H59.2] ~LB
PushClip [L41.4 T23.2 W72 H59.2]
Text 'Alpha' at (69.4,31.2) ~T Left/Top max=36x14.4
Line (49.4,38.4) (65.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,45.6) ~T Left/Top max=36x14.4
Line (49.4,52.8) (65.4,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (69.4,60) ~T Left/Top max=36x14.4
Line (49.4,67.2) (65.4,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftMiddle Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 161.3, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T161.3 W72 H59.2] ~LB
PushClip [L41.4 T161.3 W72 H59.2]
Text 'Alpha' at (69.4,169.3) ~T Left/Top max=36x14.4
Line (49.4,176.5) (65.4,176.5) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,183.7) ~T Left/Top max=36x14.4
Line (49.4,190.9) (65.4,190.9) stroke=#FFC88D00 ~SY
Text 'Gamma' at (69.4,198.1) ~T Left/Top max=36x14.4
Line (49.4,205.3) (65.4,205.3) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftBottom Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 299.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T299.4 W72 H59.2] ~LB
PushClip [L41.4 T299.4 W72 H59.2]
Text 'Alpha' at (69.4,307.4) ~T Left/Top max=36x14.4
Line (49.4,314.6) (65.4,314.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,321.8) ~T Left/Top max=36x14.4
Line (49.4,329) (65.4,329) stroke=#FFC88D00 ~SY
Text 'Gamma' at (69.4,336.2) ~T Left/Top max=36x14.4
Line (49.4,343.4) (65.4,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightTop Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightMiddle Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 161.3, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T161.3 W72 H59.2] ~LB
PushClip [L504.8 T161.3 W72 H59.2]
Text 'Alpha' at (532.8,169.3) ~T Left/Top max=36x14.4
Line (512.8,176.5) (528.8,176.5) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,183.7) ~T Left/Top max=36x14.4
Line (512.8,190.9) (528.8,190.9) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,198.1) ~T Left/Top max=36x14.4
Line (512.8,205.3) (528.8,205.3) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightBottom Inside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 299.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T299.4 W72 H59.2] ~LB
PushClip [L504.8 T299.4 W72 H59.2]
Text 'Alpha' at (532.8,307.4) ~T Left/Top max=36x14.4
Line (512.8,314.6) (528.8,314.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,321.8) ~T Left/Top max=36x14.4
Line (512.8,329) (528.8,329) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,336.2) ~T Left/Top max=36x14.4
Line (512.8,343.4) (528.8,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopLeft Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 82.39999999999999, 551.4, 284.20000000000005],
        plot_and_axis_area: [8.0, 75.19999999999999, 584.0, 316.8],
        legend_areas: &[[33.4, 7.999999999999993, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T82.4 W551.4 H284.2]
Line (38.8059,363.8137) (309.1,317.3758) (579.3941,270.9379) stroke=#FF4E9A06 ~SE
Line (38.8059,363.8137) (309.1,270.9379) (579.3941,178.0621) stroke=#FFC88D00 ~SE
Line (38.8059,363.8137) (309.1,224.5) (579.3941,85.1863) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T82.4 W551.4 H284.2] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L33.4 T8 W72 H59.2] ~LB
PushClip [L33.4 T8 W72 H59.2]
Text 'Alpha' at (61.4,16) ~T Left/Top max=36x14.4
Line (41.4,23.2) (57.4,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (61.4,30.4) ~T Left/Top max=36x14.4
Line (41.4,37.6) (57.4,37.6) stroke=#FFC88D00 ~SY
Text 'Gamma' at (61.4,44.8) ~T Left/Top max=36x14.4
Line (41.4,52) (57.4,52) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopCenter Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 82.39999999999999, 551.4, 284.20000000000005],
        plot_and_axis_area: [8.0, 75.19999999999999, 584.0, 316.8],
        legend_areas: &[[273.09999999999997, 7.999999999999993, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T82.4 W551.4 H284.2]
Line (38.8059,363.8137) (309.1,317.3758) (579.3941,270.9379) stroke=#FF4E9A06 ~SE
Line (38.8059,363.8137) (309.1,270.9379) (579.3941,178.0621) stroke=#FFC88D00 ~SE
Line (38.8059,363.8137) (309.1,224.5) (579.3941,85.1863) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T82.4 W551.4 H284.2] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L273.1 T8 W72 H59.2] ~LB
PushClip [L273.1 T8 W72 H59.2]
Text 'Alpha' at (301.1,16) ~T Left/Top max=36x14.4
Line (281.1,23.2) (297.1,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (301.1,30.4) ~T Left/Top max=36x14.4
Line (281.1,37.6) (297.1,37.6) stroke=#FFC88D00 ~SY
Text 'Gamma' at (301.1,44.8) ~T Left/Top max=36x14.4
Line (281.1,52) (297.1,52) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopRight Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 82.39999999999999, 551.4, 284.20000000000005],
        plot_and_axis_area: [8.0, 75.19999999999999, 584.0, 316.8],
        legend_areas: &[[512.8, 7.999999999999993, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T82.4 W551.4 H284.2]
Line (38.8059,363.8137) (309.1,317.3758) (579.3941,270.9379) stroke=#FF4E9A06 ~SE
Line (38.8059,363.8137) (309.1,270.9379) (579.3941,178.0621) stroke=#FFC88D00 ~SE
Line (38.8059,363.8137) (309.1,224.5) (579.3941,85.1863) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T82.4 W551.4 H284.2] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L512.8 T8 W72 H59.2] ~LB
PushClip [L512.8 T8 W72 H59.2]
Text 'Alpha' at (540.8,16) ~T Left/Top max=36x14.4
Line (520.8,23.2) (536.8,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (540.8,30.4) ~T Left/Top max=36x14.4
Line (520.8,37.6) (536.8,37.6) stroke=#FFC88D00 ~SY
Text 'Gamma' at (540.8,44.8) ~T Left/Top max=36x14.4
Line (520.8,52) (536.8,52) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomLeft Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 284.20000000000005],
        plot_and_axis_area: [8.0, 8.0, 584.0, 316.8],
        legend_areas: &[[33.4, 332.8, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H284.2]
Line (38.8059,296.6137) (309.1,250.1758) (579.3941,203.7379) stroke=#FF4E9A06 ~SE
Line (38.8059,296.6137) (309.1,203.7379) (579.3941,110.8621) stroke=#FFC88D00 ~SE
Line (38.8059,296.6137) (309.1,157.3) (579.3941,17.9863) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H284.2] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L33.4 T332.8 W72 H59.2] ~LB
PushClip [L33.4 T332.8 W72 H59.2]
Text 'Alpha' at (61.4,340.8) ~T Left/Top max=36x14.4
Line (41.4,348) (57.4,348) stroke=#FF4E9A06 ~SY
Text 'Beta' at (61.4,355.2) ~T Left/Top max=36x14.4
Line (41.4,362.4) (57.4,362.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (61.4,369.6) ~T Left/Top max=36x14.4
Line (41.4,376.8) (57.4,376.8) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomCenter Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 284.20000000000005],
        plot_and_axis_area: [8.0, 8.0, 584.0, 316.8],
        legend_areas: &[[273.09999999999997, 332.8, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H284.2]
Line (38.8059,296.6137) (309.1,250.1758) (579.3941,203.7379) stroke=#FF4E9A06 ~SE
Line (38.8059,296.6137) (309.1,203.7379) (579.3941,110.8621) stroke=#FFC88D00 ~SE
Line (38.8059,296.6137) (309.1,157.3) (579.3941,17.9863) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H284.2] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L273.1 T332.8 W72 H59.2] ~LB
PushClip [L273.1 T332.8 W72 H59.2]
Text 'Alpha' at (301.1,340.8) ~T Left/Top max=36x14.4
Line (281.1,348) (297.1,348) stroke=#FF4E9A06 ~SY
Text 'Beta' at (301.1,355.2) ~T Left/Top max=36x14.4
Line (281.1,362.4) (297.1,362.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (301.1,369.6) ~T Left/Top max=36x14.4
Line (281.1,376.8) (297.1,376.8) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomRight Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 284.20000000000005],
        plot_and_axis_area: [8.0, 8.0, 584.0, 316.8],
        legend_areas: &[[512.8, 332.8, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H284.2]
Line (38.8059,296.6137) (309.1,250.1758) (579.3941,203.7379) stroke=#FF4E9A06 ~SE
Line (38.8059,296.6137) (309.1,203.7379) (579.3941,110.8621) stroke=#FFC88D00 ~SE
Line (38.8059,296.6137) (309.1,157.3) (579.3941,17.9863) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H284.2] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L512.8 T332.8 W72 H59.2] ~LB
PushClip [L512.8 T332.8 W72 H59.2]
Text 'Alpha' at (540.8,340.8) ~T Left/Top max=36x14.4
Line (520.8,348) (536.8,348) stroke=#FF4E9A06 ~SY
Text 'Beta' at (540.8,355.2) ~T Left/Top max=36x14.4
Line (520.8,362.4) (536.8,362.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (540.8,369.6) ~T Left/Top max=36x14.4
Line (520.8,376.8) (536.8,376.8) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftTop Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [113.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [88.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[8.0, 15.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L113.4 T15.2 W471.4 H351.4]
Line (118.0216,363.1549) (349.1,305.7366) (580.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (118.0216,363.1549) (349.1,248.3183) (580.1784,133.4817) stroke=#FFC88D00 ~SE
Line (118.0216,363.1549) (349.1,190.9) (580.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L113.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L8 T15.2 W72 H59.2] ~LB
PushClip [L8 T15.2 W72 H59.2]
Text 'Alpha' at (36,23.2) ~T Left/Top max=36x14.4
Line (16,30.4) (32,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (36,37.6) ~T Left/Top max=36x14.4
Line (16,44.8) (32,44.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (36,52) ~T Left/Top max=36x14.4
Line (16,59.2) (32,59.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftMiddle Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [113.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [88.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[8.0, 161.3, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L113.4 T15.2 W471.4 H351.4]
Line (118.0216,363.1549) (349.1,305.7366) (580.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (118.0216,363.1549) (349.1,248.3183) (580.1784,133.4817) stroke=#FFC88D00 ~SE
Line (118.0216,363.1549) (349.1,190.9) (580.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L113.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L8 T161.3 W72 H59.2] ~LB
PushClip [L8 T161.3 W72 H59.2]
Text 'Alpha' at (36,169.3) ~T Left/Top max=36x14.4
Line (16,176.5) (32,176.5) stroke=#FF4E9A06 ~SY
Text 'Beta' at (36,183.7) ~T Left/Top max=36x14.4
Line (16,190.9) (32,190.9) stroke=#FFC88D00 ~SY
Text 'Gamma' at (36,198.1) ~T Left/Top max=36x14.4
Line (16,205.3) (32,205.3) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftBottom Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [113.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [88.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[8.0, 307.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L113.4 T15.2 W471.4 H351.4]
Line (118.0216,363.1549) (349.1,305.7366) (580.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (118.0216,363.1549) (349.1,248.3183) (580.1784,133.4817) stroke=#FFC88D00 ~SE
Line (118.0216,363.1549) (349.1,190.9) (580.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L113.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L8 T307.4 W72 H59.2] ~LB
PushClip [L8 T307.4 W72 H59.2]
Text 'Alpha' at (36,315.4) ~T Left/Top max=36x14.4
Line (16,322.6) (32,322.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (36,329.8) ~T Left/Top max=36x14.4
Line (16,337) (32,337) stroke=#FFC88D00 ~SY
Text 'Gamma' at (36,344.2) ~T Left/Top max=36x14.4
Line (16,351.4) (32,351.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightTop Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 15.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,305.7366) (500.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,248.3183) (500.1784,133.4817) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T15.2 W72 H59.2] ~LB
PushClip [L520 T15.2 W72 H59.2]
Text 'Alpha' at (548,23.2) ~T Left/Top max=36x14.4
Line (528,30.4) (544,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,37.6) ~T Left/Top max=36x14.4
Line (528,44.8) (544,44.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,52) ~T Left/Top max=36x14.4
Line (528,59.2) (544,59.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightMiddle Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 161.3, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,305.7366) (500.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,248.3183) (500.1784,133.4817) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T161.3 W72 H59.2] ~LB
PushClip [L520 T161.3 W72 H59.2]
Text 'Alpha' at (548,169.3) ~T Left/Top max=36x14.4
Line (528,176.5) (544,176.5) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,183.7) ~T Left/Top max=36x14.4
Line (528,190.9) (544,190.9) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,198.1) ~T Left/Top max=36x14.4
Line (528,205.3) (544,205.3) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightBottom Outside Vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 307.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,305.7366) (500.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,248.3183) (500.1784,133.4817) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T307.4 W72 H59.2] ~LB
PushClip [L520 T307.4 W72 H59.2]
Text 'Alpha' at (548,315.4) ~T Left/Top max=36x14.4
Line (528,322.6) (544,322.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,329.8) ~T Left/Top max=36x14.4
Line (528,337) (544,337) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,344.2) ~T Left/Top max=36x14.4
Line (528,351.4) (544,351.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopLeft Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 53.599999999999994, 551.4, 313.00000000000006],
        plot_and_axis_area: [8.0, 46.39999999999999, 584.0, 345.6],
        legend_areas: &[[33.4, 7.999999999999993, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T53.6 W551.4 H313]
Line (38.8059,363.5314) (309.1,312.3876) (579.3941,261.2438) stroke=#FF4E9A06 ~SE
Line (38.8059,363.5314) (309.1,261.2438) (579.3941,158.9562) stroke=#FFC88D00 ~SE
Line (38.8059,363.5314) (309.1,210.1) (579.3941,56.6686) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T53.6 W551.4 H313] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L33.4 T8 W224.8 H30.4] ~LB
PushClip [L33.4 T8 W224.8 H30.4]
Text 'Alpha' at (61.4,16) ~T Left/Top max=188.8x14.4
Line (41.4,23.2) (57.4,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (141.4,16) ~T Left/Top max=108.8x14.4
Line (121.4,23.2) (137.4,23.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (214.2,16) ~T Left/Top max=36x14.4
Line (194.2,23.2) (210.2,23.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopCenter Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 53.599999999999994, 551.4, 313.00000000000006],
        plot_and_axis_area: [8.0, 46.39999999999999, 584.0, 345.6],
        legend_areas: &[[196.69999999999996, 7.999999999999993, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T53.6 W551.4 H313]
Line (38.8059,363.5314) (309.1,312.3876) (579.3941,261.2438) stroke=#FF4E9A06 ~SE
Line (38.8059,363.5314) (309.1,261.2438) (579.3941,158.9562) stroke=#FFC88D00 ~SE
Line (38.8059,363.5314) (309.1,210.1) (579.3941,56.6686) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T53.6 W551.4 H313] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L196.7 T8 W224.8 H30.4] ~LB
PushClip [L196.7 T8 W224.8 H30.4]
Text 'Alpha' at (224.7,16) ~T Left/Top max=188.8x14.4
Line (204.7,23.2) (220.7,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (304.7,16) ~T Left/Top max=108.8x14.4
Line (284.7,23.2) (300.7,23.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (377.5,16) ~T Left/Top max=36x14.4
Line (357.5,23.2) (373.5,23.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos TopRight Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 53.599999999999994, 551.4, 313.00000000000006],
        plot_and_axis_area: [8.0, 46.39999999999999, 584.0, 345.6],
        legend_areas: &[[359.99999999999994, 7.999999999999993, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T53.6 W551.4 H313]
Line (38.8059,363.5314) (309.1,312.3876) (579.3941,261.2438) stroke=#FF4E9A06 ~SE
Line (38.8059,363.5314) (309.1,261.2438) (579.3941,158.9562) stroke=#FFC88D00 ~SE
Line (38.8059,363.5314) (309.1,210.1) (579.3941,56.6686) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T53.6 W551.4 H313] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L360 T8 W224.8 H30.4] ~LB
PushClip [L360 T8 W224.8 H30.4]
Text 'Alpha' at (388,16) ~T Left/Top max=188.8x14.4
Line (368,23.2) (384,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (468,16) ~T Left/Top max=108.8x14.4
Line (448,23.2) (464,23.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (540.8,16) ~T Left/Top max=36x14.4
Line (520.8,23.2) (536.8,23.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomLeft Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 313.00000000000006],
        plot_and_axis_area: [8.0, 8.0, 584.0, 345.6],
        legend_areas: &[[33.4, 361.6, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H313]
Line (38.8059,325.1314) (309.1,273.9876) (579.3941,222.8438) stroke=#FF4E9A06 ~SE
Line (38.8059,325.1314) (309.1,222.8438) (579.3941,120.5562) stroke=#FFC88D00 ~SE
Line (38.8059,325.1314) (309.1,171.7) (579.3941,18.2686) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H313] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L33.4 T361.6 W224.8 H30.4] ~LB
PushClip [L33.4 T361.6 W224.8 H30.4]
Text 'Alpha' at (61.4,369.6) ~T Left/Top max=188.8x14.4
Line (41.4,376.8) (57.4,376.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (141.4,369.6) ~T Left/Top max=108.8x14.4
Line (121.4,376.8) (137.4,376.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (214.2,369.6) ~T Left/Top max=36x14.4
Line (194.2,376.8) (210.2,376.8) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomCenter Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 313.00000000000006],
        plot_and_axis_area: [8.0, 8.0, 584.0, 345.6],
        legend_areas: &[[196.69999999999996, 361.6, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H313]
Line (38.8059,325.1314) (309.1,273.9876) (579.3941,222.8438) stroke=#FF4E9A06 ~SE
Line (38.8059,325.1314) (309.1,222.8438) (579.3941,120.5562) stroke=#FFC88D00 ~SE
Line (38.8059,325.1314) (309.1,171.7) (579.3941,18.2686) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H313] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L196.7 T361.6 W224.8 H30.4] ~LB
PushClip [L196.7 T361.6 W224.8 H30.4]
Text 'Alpha' at (224.7,369.6) ~T Left/Top max=188.8x14.4
Line (204.7,376.8) (220.7,376.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (304.7,369.6) ~T Left/Top max=108.8x14.4
Line (284.7,376.8) (300.7,376.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (377.5,369.6) ~T Left/Top max=36x14.4
Line (357.5,376.8) (373.5,376.8) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos BottomRight Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 313.00000000000006],
        plot_and_axis_area: [8.0, 8.0, 584.0, 345.6],
        legend_areas: &[[359.99999999999994, 361.6, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H313]
Line (38.8059,325.1314) (309.1,273.9876) (579.3941,222.8438) stroke=#FF4E9A06 ~SE
Line (38.8059,325.1314) (309.1,222.8438) (579.3941,120.5562) stroke=#FFC88D00 ~SE
Line (38.8059,325.1314) (309.1,171.7) (579.3941,18.2686) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H313] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L360 T361.6 W224.8 H30.4] ~LB
PushClip [L360 T361.6 W224.8 H30.4]
Text 'Alpha' at (388,369.6) ~T Left/Top max=188.8x14.4
Line (368,376.8) (384,376.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (468,369.6) ~T Left/Top max=108.8x14.4
Line (448,376.8) (464,376.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (540.8,369.6) ~T Left/Top max=36x14.4
Line (520.8,376.8) (536.8,376.8) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftTop Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [113.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [88.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[8.0, 15.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L113.4 T15.2 W471.4 H351.4]
Line (118.0216,363.1549) (349.1,305.7366) (580.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (118.0216,363.1549) (349.1,248.3183) (580.1784,133.4817) stroke=#FFC88D00 ~SE
Line (118.0216,363.1549) (349.1,190.9) (580.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L113.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L8 T15.2 W72 H59.2] ~LB
PushClip [L8 T15.2 W72 H59.2]
Text 'Alpha' at (36,23.2) ~T Left/Top max=36x14.4
Line (16,30.4) (32,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (36,37.6) ~T Left/Top max=36x14.4
Line (16,44.8) (32,44.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (36,52) ~T Left/Top max=36x14.4
Line (16,59.2) (32,59.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftMiddle Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [113.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [88.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[8.0, 161.3, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L113.4 T15.2 W471.4 H351.4]
Line (118.0216,363.1549) (349.1,305.7366) (580.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (118.0216,363.1549) (349.1,248.3183) (580.1784,133.4817) stroke=#FFC88D00 ~SE
Line (118.0216,363.1549) (349.1,190.9) (580.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L113.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L8 T161.3 W72 H59.2] ~LB
PushClip [L8 T161.3 W72 H59.2]
Text 'Alpha' at (36,169.3) ~T Left/Top max=36x14.4
Line (16,176.5) (32,176.5) stroke=#FF4E9A06 ~SY
Text 'Beta' at (36,183.7) ~T Left/Top max=36x14.4
Line (16,190.9) (32,190.9) stroke=#FFC88D00 ~SY
Text 'Gamma' at (36,198.1) ~T Left/Top max=36x14.4
Line (16,205.3) (32,205.3) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos LeftBottom Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [113.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [88.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[8.0, 307.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L113.4 T15.2 W471.4 H351.4]
Line (118.0216,363.1549) (349.1,305.7366) (580.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (118.0216,363.1549) (349.1,248.3183) (580.1784,133.4817) stroke=#FFC88D00 ~SE
Line (118.0216,363.1549) (349.1,190.9) (580.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L113.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L8 T307.4 W72 H59.2] ~LB
PushClip [L8 T307.4 W72 H59.2]
Text 'Alpha' at (36,315.4) ~T Left/Top max=36x14.4
Line (16,322.6) (32,322.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (36,329.8) ~T Left/Top max=36x14.4
Line (16,337) (32,337) stroke=#FFC88D00 ~SY
Text 'Gamma' at (36,344.2) ~T Left/Top max=36x14.4
Line (16,351.4) (32,351.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightTop Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 15.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,305.7366) (500.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,248.3183) (500.1784,133.4817) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T15.2 W72 H59.2] ~LB
PushClip [L520 T15.2 W72 H59.2]
Text 'Alpha' at (548,23.2) ~T Left/Top max=36x14.4
Line (528,30.4) (544,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,37.6) ~T Left/Top max=36x14.4
Line (528,44.8) (544,44.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,52) ~T Left/Top max=36x14.4
Line (528,59.2) (544,59.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightMiddle Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 161.3, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,305.7366) (500.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,248.3183) (500.1784,133.4817) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T161.3 W72 H59.2] ~LB
PushClip [L520 T161.3 W72 H59.2]
Text 'Alpha' at (548,169.3) ~T Left/Top max=36x14.4
Line (528,176.5) (544,176.5) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,183.7) ~T Left/Top max=36x14.4
Line (528,190.9) (544,190.9) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,198.1) ~T Left/Top max=36x14.4
Line (528,205.3) (544,205.3) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"pos RightBottom Outside Horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 307.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,305.7366) (500.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,248.3183) (500.1784,133.4817) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T307.4 W72 H59.2] ~LB
PushClip [L520 T307.4 W72 H59.2]
Text 'Alpha' at (548,315.4) ~T Left/Top max=36x14.4
Line (528,322.6) (544,322.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,329.8) ~T Left/Top max=36x14.4
Line (528,337) (544,337) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,344.2) ~T Left/Top max=36x14.4
Line (528,351.4) (544,351.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"title outside RightTop"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 15.2, 72.0, 73.6]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,305.7366) (500.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,248.3183) (500.1784,133.4817) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T15.2 W72 H73.6] ~LB
Text 'Series' at (528,23.2) ~B Left/Top max=none
PushClip [L520 T15.2 W72 H73.6]
Text 'Alpha' at (548,37.6) ~T Left/Top max=36x14.4
Line (528,44.8) (544,44.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,52) ~T Left/Top max=36x14.4
Line (528,59.2) (544,59.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,66.4) ~T Left/Top max=36x14.4
Line (528,73.6) (544,73.6) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"long title inside"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[365.59999999999997, 23.2, 211.2, 73.6]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L365.6 T23.2 W211.2 H73.6] ~LB
Text 'A much longer legend title' at (373.6,31.2) ~B Left/Top max=none
PushClip [L365.6 T23.2 W211.2 H73.6]
Text 'Alpha' at (393.6,45.6) ~T Left/Top max=175.2x14.4
Line (373.6,52.8) (389.6,52.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (393.6,60) ~T Left/Top max=175.2x14.4
Line (373.6,67.2) (389.6,67.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (393.6,74.4) ~T Left/Top max=175.2x14.4
Line (373.6,81.6) (389.6,81.6) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"title horizontal TopCenter outside"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 68.0, 551.4, 298.6],
        plot_and_axis_area: [8.0, 60.8, 584.0, 331.2],
        legend_areas: &[[196.69999999999996, 8.0, 224.8, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T68 W551.4 H298.6]
Line (38.8059,363.6725) (309.1,314.8817) (579.3941,266.0908) stroke=#FF4E9A06 ~SE
Line (38.8059,363.6725) (309.1,266.0908) (579.3941,168.5092) stroke=#FFC88D00 ~SE
Line (38.8059,363.6725) (309.1,217.3) (579.3941,70.9275) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T68 W551.4 H298.6] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L196.7 T8 W224.8 H44.8] ~LB
Text 'Series' at (204.7,16) ~B Left/Top max=none
PushClip [L196.7 T8 W224.8 H44.8]
Text 'Alpha' at (224.7,30.4) ~T Left/Top max=188.8x14.4
Line (204.7,37.6) (220.7,37.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (304.7,30.4) ~T Left/Top max=108.8x14.4
Line (284.7,37.6) (300.7,37.6) stroke=#FFC88D00 ~SY
Text 'Gamma' at (377.5,30.4) ~T Left/Top max=36x14.4
Line (357.5,37.6) (373.5,37.6) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"title font 16 colour"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[510.79999999999995, 23.2, 66.0, 71.2]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L510.8 T23.2 W66 H71.2] ~LB
Text 'T' at (518.8,31.2) fill=#FF0000FF font=TF size=16 weight=700 rot=0 Left/Top max=none
PushClip [L510.8 T23.2 W66 H71.2]
Text 'Alpha' at (538.8,50.4) fill=#FFFF0000 font=IF size=10 weight=700 rot=0 Left/Top max=30x12
Line (518.8,56.4) (534.8,56.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (538.8,62.4) fill=#FFFF0000 font=IF size=10 weight=700 rot=0 Left/Top max=30x12
Line (518.8,68.4) (534.8,68.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (538.8,74.4) fill=#FFFF0000 font=IF size=10 weight=700 rot=0 Left/Top max=30x12
Line (518.8,80.4) (534.8,80.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups vertical outside"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 15.2, 72.0, 102.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,320.0912) (500.1784,277.0275) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,277.0275) (500.1784,190.9) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,233.9637) (500.1784,104.7725) stroke=#FFCC0000 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T15.2 W72 H102.4] ~LB
PushClip [L520 T15.2 W72 H102.4]
Text 'One' at (528,23.2) ~T Left/Top max=none
Text 'Alpha' at (548,37.6) ~T Left/Top max=36x14.4
Line (528,44.8) (544,44.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,52) ~T Left/Top max=36x14.4
Line (528,59.2) (544,59.2) stroke=#FFC88D00 ~SY
Text 'Two' at (528,66.4) ~T Left/Top max=none
Text 'Gamma' at (548,80.8) ~T Left/Top max=36x14.4
Line (528,88) (544,88) stroke=#FFCC0000 ~SY
Text 'Delta' at (548,95.2) ~T Left/Top max=36x14.4
Line (528,102.4) (544,102.4) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups vertical some ungrouped"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 88.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H88] ~LB
PushClip [L504.8 T23.2 W72 H88]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Gamma' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFCC0000 ~SY
Text 'G' at (512.8,60) ~T Left/Top max=none
Text 'Beta' at (532.8,74.4) ~T Left/Top max=36x14.4
Line (512.8,81.6) (528.8,81.6) stroke=#FFC88D00 ~SY
Text 'Delta' at (532.8,88.8) ~T Left/Top max=36x14.4
Line (512.8,96) (528.8,96) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[123.09999999999997, 23.2, 372.0, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L123.1 T23.2 W372 H30.4] ~LB
PushClip [L123.1 T23.2 W372 H30.4]
Text 'One' at (143.1,31.2) ~T Left/Top max=none
Text 'Alpha' at (196.7,31.2) ~T Left/Top max=290.4x14.4
Line (176.7,38.4) (192.7,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (276.7,31.2) ~T Left/Top max=210.4x14.4
Line (256.7,38.4) (272.7,38.4) stroke=#FFC88D00 ~SY
Text 'Two' at (317.5,31.2) ~T Left/Top max=none
Text 'Gamma' at (371.1,31.2) ~T Left/Top max=116x14.4
Line (351.1,38.4) (367.1,38.4) stroke=#FFCC0000 ~SY
Text 'Delta' at (451.1,31.2) ~T Left/Top max=36x14.4
Line (431.1,38.4) (447.1,38.4) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups font"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 124.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H124] ~LB
Text 'T' at (512.8,31.2) ~B Left/Top max=none
PushClip [L504.8 T23.2 W72 H124]
Text 'One' at (512.8,45.6) fill=#FF000000 font=GF size=15 weight=700 rot=0 Left/Top max=none
Text 'Alpha' at (532.8,63.6) ~T Left/Top max=36x14.4
Line (512.8,70.8) (528.8,70.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,78) ~T Left/Top max=36x14.4
Line (512.8,85.2) (528.8,85.2) stroke=#FFC88D00 ~SY
Text 'Two' at (512.8,92.4) fill=#FF000000 font=GF size=15 weight=700 rot=0 Left/Top max=none
Text 'Gamma' at (532.8,110.4) ~T Left/Top max=36x14.4
Line (512.8,117.6) (528.8,117.6) stroke=#FFCC0000 ~SY
Text 'Delta' at (532.8,124.8) ~T Left/Top max=36x14.4
Line (512.8,132) (528.8,132) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"maxwidth horizontal 8"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 68.0, 551.4, 298.6],
        plot_and_axis_area: [8.0, 60.8, 584.0, 331.2],
        legend_areas: &[[209.09999999999997, 8.0, 200.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T68 W551.4 H298.6]
Line (38.8059,363.6725) (309.1,345.376) (579.3941,327.0794) stroke=#FF4E9A06 ~SE
Line (38.8059,363.6725) (309.1,327.0794) (579.3941,290.4863) stroke=#FFC88D00 ~SE
Line (38.8059,363.6725) (309.1,308.7828) (579.3941,253.8931) stroke=#FFCC0000 ~SE
Line (38.8059,363.6725) (309.1,290.4863) (579.3941,217.3) stroke=#FF204A87 ~SE
Line (38.8059,363.6725) (309.1,272.1897) (579.3941,180.7069) stroke=#FFFF0000 ~SE
Line (38.8059,363.6725) (309.1,253.8931) (579.3941,144.1137) stroke=#FFFFA500 ~SE
Line (38.8059,363.6725) (309.1,235.5966) (579.3941,107.5206) stroke=#FFFFFF00 ~SE
Line (38.8059,363.6725) (309.1,217.3) (579.3941,70.9275) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T68 W551.4 H298.6] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L209.1 T8 W200 H44.8] ~LB
PushClip [L209.1 T8 W200 H44.8]
Text 'Alpha' at (237.1,16) ~T Left/Top max=164x14.4
Line (217.1,23.2) (233.1,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (317.1,16) ~T Left/Top max=84x14.4
Line (297.1,23.2) (313.1,23.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (237.1,30.4) ~T Left/Top max=164x14.4
Line (217.1,37.6) (233.1,37.6) stroke=#FFCC0000 ~SY
Text 'Delta' at (317.1,30.4) ~T Left/Top max=84x14.4
Line (297.1,37.6) (313.1,37.6) stroke=#FF204A87 ~SY
Text 'Epsilon' at (237.1,44.8) ~T Left/Top max=164x14.4
Line (217.1,52) (233.1,52) stroke=#FFFF0000 ~SY
Text 'Zeta' at (331.5,44.8) ~T Left/Top max=69.6x14.4
Line (311.5,52) (327.5,52) stroke=#FFFFA500 ~SY
Text 'Eta' at (237.1,59.2) ~T Left/Top max=164x14.4
Line (217.1,66.4) (233.1,66.4) stroke=#FFFFFF00 ~SY
Text 'Theta' at (302.7,59.2) ~T Left/Top max=98.4x14.4
Line (282.7,66.4) (298.7,66.4) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"maxwidth horizontal 8 inside"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[184.09999999999997, 23.2, 250.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,341.623) (579.3941,320.0912) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,298.5593) (579.3941,233.9637) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF204A87 ~SE
Line (38.8059,363.1549) (309.1,255.4956) (579.3941,147.8363) stroke=#FFFF0000 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFFFA500 ~SE
Line (38.8059,363.1549) (309.1,212.4319) (579.3941,61.7088) stroke=#FFFFFF00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L184.1 T23.2 W250 H44.8] ~LB
PushClip [L184.1 T23.2 W250 H44.8]
Text 'Alpha' at (212.1,31.2) ~T Left/Top max=214x14.4
Line (192.1,38.4) (208.1,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (292.1,31.2) ~T Left/Top max=134x14.4
Line (272.1,38.4) (288.1,38.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (364.9,31.2) ~T Left/Top max=61.2x14.4
Line (344.9,38.4) (360.9,38.4) stroke=#FFCC0000 ~SY
Text 'Delta' at (212.1,45.6) ~T Left/Top max=214x14.4
Line (192.1,52.8) (208.1,52.8) stroke=#FF204A87 ~SY
Text 'Epsilon' at (292.1,45.6) ~T Left/Top max=134x14.4
Line (272.1,52.8) (288.1,52.8) stroke=#FFFF0000 ~SY
Text 'Zeta' at (386.5,45.6) ~T Left/Top max=39.6x14.4
Line (366.5,52.8) (382.5,52.8) stroke=#FFFFA500 ~SY
Text 'Eta' at (212.1,60) ~T Left/Top max=214x14.4
Line (192.1,67.2) (208.1,67.2) stroke=#FFFFFF00 ~SY
Text 'Theta' at (277.7,60) ~T Left/Top max=148.4x14.4
Line (257.7,67.2) (273.7,67.2) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"horizontal 8 no max outside bottom"#,
        width: 400.0,
        height: 300.0,
        plot_area: [33.4, 15.2, 351.40000000000003, 198.60000000000002],
        plot_and_axis_area: [8.0, 8.0, 384.0, 231.20000000000002],
        legend_areas: &[[56.69999999999999, 247.20000000000002, 304.8, 44.8]],
        calls: r#"PushClip [L0 T0 W400 H300]
PushClip [L33.4 T15.2 W351.4 H198.6]
Line (36.8451,211.8529) (209.1,199.6838) (381.3549,187.5147) stroke=#FF4E9A06 ~SE
Line (36.8451,211.8529) (209.1,187.5147) (381.3549,163.1765) stroke=#FFC88D00 ~SE
Line (36.8451,211.8529) (209.1,175.3456) (381.3549,138.8382) stroke=#FFCC0000 ~SE
Line (36.8451,211.8529) (209.1,163.1765) (381.3549,114.5) stroke=#FF204A87 ~SE
Line (36.8451,211.8529) (209.1,151.0074) (381.3549,90.1618) stroke=#FFFF0000 ~SE
Line (36.8451,211.8529) (209.1,138.8382) (381.3549,65.8235) stroke=#FFFFA500 ~SE
Line (36.8451,211.8529) (209.1,126.6691) (381.3549,41.4853) stroke=#FFFFFF00 ~SE
Line (36.8451,211.8529) (209.1,114.5) (381.3549,17.1471) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T15.2 W351.4 H198.6] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L56.7 T247.2 W304.8 H44.8] ~LB
PushClip [L56.7 T247.2 W304.8 H44.8]
Text 'Alpha' at (84.7,255.2) ~T Left/Top max=268.8x14.4
Line (64.7,262.4) (80.7,262.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (164.7,255.2) ~T Left/Top max=188.8x14.4
Line (144.7,262.4) (160.7,262.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (237.5,255.2) ~T Left/Top max=116x14.4
Line (217.5,262.4) (233.5,262.4) stroke=#FFCC0000 ~SY
Text 'Delta' at (317.5,255.2) ~T Left/Top max=36x14.4
Line (297.5,262.4) (313.5,262.4) stroke=#FF204A87 ~SY
Text 'Epsilon' at (84.7,269.6) ~T Left/Top max=268.8x14.4
Line (64.7,276.8) (80.7,276.8) stroke=#FFFF0000 ~SY
Text 'Zeta' at (179.1,269.6) ~T Left/Top max=174.4x14.4
Line (159.1,276.8) (175.1,276.8) stroke=#FFFFA500 ~SY
Text 'Eta' at (251.9,269.6) ~T Left/Top max=101.6x14.4
Line (231.9,276.8) (247.9,276.8) stroke=#FFFFFF00 ~SY
Text 'Theta' at (317.5,269.6) ~T Left/Top max=36x14.4
Line (297.5,276.8) (313.5,276.8) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"maxheight vertical 8 outside"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 393.0, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 425.59999999999997, 384.0],
        legend_areas: &[[441.59999999999997, 15.2, 150.4, 73.6]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W393 H351.4]
Line (37.2529,363.1549) (229.9,341.623) (422.5471,320.0912) stroke=#FF4E9A06 ~SE
Line (37.2529,363.1549) (229.9,320.0912) (422.5471,277.0275) stroke=#FFC88D00 ~SE
Line (37.2529,363.1549) (229.9,298.5593) (422.5471,233.9637) stroke=#FFCC0000 ~SE
Line (37.2529,363.1549) (229.9,277.0275) (422.5471,190.9) stroke=#FF204A87 ~SE
Line (37.2529,363.1549) (229.9,255.4956) (422.5471,147.8363) stroke=#FFFF0000 ~SE
Line (37.2529,363.1549) (229.9,233.9637) (422.5471,104.7725) stroke=#FFFFA500 ~SE
Line (37.2529,363.1549) (229.9,212.4319) (422.5471,61.7088) stroke=#FFFFFF00 ~SE
Line (37.2529,363.1549) (229.9,190.9) (422.5471,18.6451) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T15.2 W393 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L441.6 T15.2 W150.4 H73.6] ~LB
PushClip [L441.6 T15.2 W150.4 H73.6]
Text 'Alpha' at (469.6,23.2) ~T Left/Top max=114.4x14.4
Line (449.6,30.4) (465.6,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (469.6,37.6) ~T Left/Top max=114.4x14.4
Line (449.6,44.8) (465.6,44.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (469.6,52) ~T Left/Top max=114.4x14.4
Line (449.6,59.2) (465.6,59.2) stroke=#FFCC0000 ~SY
Text 'Delta' at (469.6,66.4) ~T Left/Top max=114.4x14.4
Line (449.6,73.6) (465.6,73.6) stroke=#FF204A87 ~SY
Text 'Epsilon' at (533.6,23.2) ~T Left/Top max=50.4x14.4
Line (513.6,30.4) (529.6,30.4) stroke=#FFFF0000 ~SY
Text 'Zeta' at (533.6,37.6) ~T Left/Top max=50.4x14.4
Line (513.6,44.8) (529.6,44.8) stroke=#FFFFA500 ~SY
Text 'Eta' at (533.6,52) ~T Left/Top max=50.4x14.4
Line (513.6,59.2) (529.6,59.2) stroke=#FFFFFF00 ~SY
Text 'Theta' at (533.6,66.4) ~T Left/Top max=50.4x14.4
Line (513.6,73.6) (529.6,73.6) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"maxheight vertical 8 inside"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[426.4, 23.2, 150.4, 73.6]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,341.623) (579.3941,320.0912) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,298.5593) (579.3941,233.9637) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF204A87 ~SE
Line (38.8059,363.1549) (309.1,255.4956) (579.3941,147.8363) stroke=#FFFF0000 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFFFA500 ~SE
Line (38.8059,363.1549) (309.1,212.4319) (579.3941,61.7088) stroke=#FFFFFF00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L426.4 T23.2 W150.4 H73.6] ~LB
PushClip [L426.4 T23.2 W150.4 H73.6]
Text 'Alpha' at (454.4,31.2) ~T Left/Top max=114.4x14.4
Line (434.4,38.4) (450.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (454.4,45.6) ~T Left/Top max=114.4x14.4
Line (434.4,52.8) (450.4,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (454.4,60) ~T Left/Top max=114.4x14.4
Line (434.4,67.2) (450.4,67.2) stroke=#FFCC0000 ~SY
Text 'Delta' at (454.4,74.4) ~T Left/Top max=114.4x14.4
Line (434.4,81.6) (450.4,81.6) stroke=#FF204A87 ~SY
Text 'Epsilon' at (518.4,31.2) ~T Left/Top max=50.4x14.4
Line (498.4,38.4) (514.4,38.4) stroke=#FFFF0000 ~SY
Text 'Zeta' at (518.4,45.6) ~T Left/Top max=50.4x14.4
Line (498.4,52.8) (514.4,52.8) stroke=#FFFFA500 ~SY
Text 'Eta' at (518.4,60) ~T Left/Top max=50.4x14.4
Line (498.4,67.2) (514.4,67.2) stroke=#FFFFFF00 ~SY
Text 'Theta' at (518.4,74.4) ~T Left/Top max=50.4x14.4
Line (498.4,81.6) (514.4,81.6) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"vertical 8 small height outside"#,
        width: 400.0,
        height: 150.0,
        plot_area: [33.4, 15.2, 193.00000000000003, 101.4],
        plot_and_axis_area: [8.0, 8.0, 225.60000000000002, 134.0],
        legend_areas: &[[241.60000000000002, 15.2, 150.4, 88.0]],
        calls: r#"PushClip [L0 T0 W400 H150]
PushClip [L33.4 T15.2 W193 H101.4]
Line (35.2922,115.6059) (129.9,109.3926) (224.5078,103.1794) stroke=#FF4E9A06 ~SE
Line (35.2922,115.6059) (129.9,103.1794) (224.5078,90.7529) stroke=#FFC88D00 ~SE
Line (35.2922,115.6059) (129.9,96.9662) (224.5078,78.3265) stroke=#FFCC0000 ~SE
Line (35.2922,115.6059) (129.9,90.7529) (224.5078,65.9) stroke=#FF204A87 ~SE
Line (35.2922,115.6059) (129.9,84.5397) (224.5078,53.4735) stroke=#FFFF0000 ~SE
Line (35.2922,115.6059) (129.9,78.3265) (224.5078,41.0471) stroke=#FFFFA500 ~SE
Line (35.2922,115.6059) (129.9,72.1132) (224.5078,28.6206) stroke=#FFFFFF00 ~SE
Line (35.2922,115.6059) (129.9,65.9) (224.5078,16.1941) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T15.2 W193 H101.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L241.6 T15.2 W150.4 H88] ~LB
PushClip [L241.6 T15.2 W150.4 H88]
Text 'Alpha' at (269.6,23.2) ~T Left/Top max=114.4x14.4
Line (249.6,30.4) (265.6,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (269.6,37.6) ~T Left/Top max=114.4x14.4
Line (249.6,44.8) (265.6,44.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (269.6,52) ~T Left/Top max=114.4x14.4
Line (249.6,59.2) (265.6,59.2) stroke=#FFCC0000 ~SY
Text 'Delta' at (269.6,66.4) ~T Left/Top max=114.4x14.4
Line (249.6,73.6) (265.6,73.6) stroke=#FF204A87 ~SY
Text 'Epsilon' at (269.6,80.8) ~T Left/Top max=114.4x14.4
Line (249.6,88) (265.6,88) stroke=#FFFF0000 ~SY
Text 'Zeta' at (348,23.2) ~T Left/Top max=36x14.4
Line (328,30.4) (344,30.4) stroke=#FFFFA500 ~SY
Text 'Eta' at (348,37.6) ~T Left/Top max=36x14.4
Line (328,44.8) (344,44.8) stroke=#FFFFFF00 ~SY
Text 'Theta' at (348,52) ~T Left/Top max=36x14.4
Line (328,59.2) (344,59.2) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"vertical 8 small height inside"#,
        width: 400.0,
        height: 150.0,
        plot_area: [33.4, 15.2, 351.40000000000003, 101.4],
        plot_and_axis_area: [8.0, 8.0, 384.0, 134.0],
        legend_areas: &[[226.4, 23.2, 150.4, 73.6]],
        calls: r#"PushClip [L0 T0 W400 H150]
PushClip [L33.4 T15.2 W351.4 H101.4]
Line (36.8451,115.6059) (209.1,109.3926) (381.3549,103.1794) stroke=#FF4E9A06 ~SE
Line (36.8451,115.6059) (209.1,103.1794) (381.3549,90.7529) stroke=#FFC88D00 ~SE
Line (36.8451,115.6059) (209.1,96.9662) (381.3549,78.3265) stroke=#FFCC0000 ~SE
Line (36.8451,115.6059) (209.1,90.7529) (381.3549,65.9) stroke=#FF204A87 ~SE
Line (36.8451,115.6059) (209.1,84.5397) (381.3549,53.4735) stroke=#FFFF0000 ~SE
Line (36.8451,115.6059) (209.1,78.3265) (381.3549,41.0471) stroke=#FFFFA500 ~SE
Line (36.8451,115.6059) (209.1,72.1132) (381.3549,28.6206) stroke=#FFFFFF00 ~SE
Line (36.8451,115.6059) (209.1,65.9) (381.3549,16.1941) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T15.2 W351.4 H101.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L226.4 T23.2 W150.4 H73.6] ~LB
PushClip [L226.4 T23.2 W150.4 H73.6]
Text 'Alpha' at (254.4,31.2) ~T Left/Top max=114.4x14.4
Line (234.4,38.4) (250.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (254.4,45.6) ~T Left/Top max=114.4x14.4
Line (234.4,52.8) (250.4,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (254.4,60) ~T Left/Top max=114.4x14.4
Line (234.4,67.2) (250.4,67.2) stroke=#FFCC0000 ~SY
Text 'Delta' at (254.4,74.4) ~T Left/Top max=114.4x14.4
Line (234.4,81.6) (250.4,81.6) stroke=#FF204A87 ~SY
Text 'Epsilon' at (318.4,31.2) ~T Left/Top max=50.4x14.4
Line (298.4,38.4) (314.4,38.4) stroke=#FFFF0000 ~SY
Text 'Zeta' at (318.4,45.6) ~T Left/Top max=50.4x14.4
Line (298.4,52.8) (314.4,52.8) stroke=#FFFFA500 ~SY
Text 'Eta' at (318.4,60) ~T Left/Top max=50.4x14.4
Line (298.4,67.2) (314.4,67.2) stroke=#FFFFFF00 ~SY
Text 'Theta' at (318.4,74.4) ~T Left/Top max=50.4x14.4
Line (298.4,81.6) (314.4,81.6) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"maxwidth vertical"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 503.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 536.0, 384.0],
        legend_areas: &[[552.0, 15.2, 40.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W503.4 H351.4]
Line (38.3353,363.1549) (285.1,305.7366) (531.8647,248.3183) stroke=#FF4E9A06 ~SE
Line (38.3353,363.1549) (285.1,248.3183) (531.8647,133.4817) stroke=#FFC88D00 ~SE
Line (38.3353,363.1549) (285.1,190.9) (531.8647,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W503.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L552 T15.2 W40 H59.2] ~LB
PushClip [L552 T15.2 W40 H59.2]
Text 'Alpha' at (580,23.2) ~T Left/Top max=4x14.4
Line (560,30.4) (576,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (580,37.6) ~T Left/Top max=4x14.4
Line (560,44.8) (576,44.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (580,52) ~T Left/Top max=4x14.4
Line (560,59.2) (576,59.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"reverse"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Gamma' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FFCC0000 ~SY
Text 'Beta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFC88D00 ~SY
Text 'Alpha' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FF4E9A06 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"symbol right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (512.8,31.2) ~T Left/Top max=36x14.4
Line (552.8,38.4) (568.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (512.8,45.6) ~T Left/Top max=36x14.4
Line (545.6,52.8) (561.6,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (512.8,60) ~T Left/Top max=36x14.4
Line (552.8,67.2) (568.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"align center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 73.6]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H73.6] ~LB
Text 'Title' at (512.8,31.2) ~B Left/Top max=none
PushClip [L504.8 T23.2 W72 H73.6]
Text 'Alpha' at (550.8,45.6) ~T Center/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (550.8,60) ~T Center/Top max=36x14.4
Line (516.4,67.2) (532.4,67.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (550.8,74.4) ~T Center/Top max=36x14.4
Line (512.8,81.6) (528.8,81.6) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"align right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (568.8,31.2) ~T Right/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (568.8,45.6) ~T Right/Top max=36x14.4
Line (520,52.8) (536,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (568.8,60) ~T Right/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"align right symbol right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (548.8,31.2) ~T Right/Top max=36x14.4
Line (552.8,38.4) (568.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548.8,45.6) ~T Right/Top max=36x14.4
Line (552.8,52.8) (568.8,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548.8,60) ~T Right/Top max=36x14.4
Line (552.8,67.2) (568.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"horizontal symbol right align center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (530.8,31.2) ~T Center/Top max=36x14.4
Line (552.8,38.4) (568.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (530.8,45.6) ~T Center/Top max=36x14.4
Line (549.2,52.8) (565.2,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (530.8,60) ~T Center/Top max=36x14.4
Line (552.8,67.2) (568.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"background border"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] fill=#FFFFFFE0 stroke=#FF000000 t=2 PreferSharpness
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"background only"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] fill=#FFFFFFE0 stroke=#00000000 t=1 PreferSharpness
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"spacings"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[408.79999999999995, 15.2, 176.0, 40.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L408.8 T15.2 W176 H40.8] ~LB
PushClip [L408.8 T15.2 W176 H40.8]
Text 'Alpha' at (450.8,17.2) ~T Left/Top max=132x14.4
Line (410.8,24.4) (440.8,24.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (450.8,35.6) ~T Left/Top max=132x14.4
Line (410.8,42.8) (440.8,42.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (546.8,17.2) ~T Left/Top max=36x14.4
Line (506.8,24.4) (536.8,24.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"spacings horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[501.79999999999995, 18.2, 80.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L501.8 T18.2 W80 H59.2] ~LB
PushClip [L501.8 T18.2 W80 H59.2]
Text 'Alpha' at (543.8,20.2) ~T Left/Top max=36x14.4
Line (503.8,27.4) (533.8,27.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (543.8,38.6) ~T Left/Top max=36x14.4
Line (503.8,45.8) (533.8,45.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (543.8,57) ~T Left/Top max=36x14.4
Line (503.8,64.2) (533.8,64.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"invisible shown"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,45.6) fill=#40000001 font=Segoe UI size=12 weight=400 rot=0 Left/Top max=36x14.4
Text 'Gamma' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"invisible hidden"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H44.8] ~LB
PushClip [L504.8 T23.2 W72 H44.8]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Gamma' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"invisible text colour"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,45.6) fill=#FFFF0000 font=Segoe UI size=12 weight=400 rot=0 Left/Top max=36x14.4
Text 'Gamma' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"render in legend false, empty title"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H44.8] ~LB
PushClip [L504.8 T23.2 W72 H44.8]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Delta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"two keyed"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 72.0, 59.199999999999996], [504.79999999999995, 299.40000000000003, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W72 H59.2] ~LB
Text 'a' at (49.4,31.2) ~B Left/Top max=none
PushClip [L41.4 T23.2 W72 H59.2]
Text 'Alpha' at (69.4,45.6) ~T Left/Top max=36x14.4
Line (49.4,52.8) (65.4,52.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,60) ~T Left/Top max=36x14.4
Line (49.4,67.2) (65.4,67.2) stroke=#FFC88D00 ~SY
PopClip
Rectangle [L504.8 T299.4 W72 H59.2] ~LB
Text 'b' at (512.8,307.4) ~B Left/Top max=none
PushClip [L504.8 T299.4 W72 H59.2]
Text 'Gamma' at (532.8,321.8) ~T Left/Top max=36x14.4
Line (512.8,329) (528.8,329) stroke=#FFCC0000 ~SY
Text 'Delta' at (532.8,336.2) ~T Left/Top max=36x14.4
Line (512.8,343.4) (528.8,343.4) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"two legends one keyed series unkeyed"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 72.0, 44.8], [504.79999999999995, 328.20000000000005, 72.0, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W72 H44.8] ~LB
PushClip [L41.4 T23.2 W72 H44.8]
Text 'Alpha' at (69.4,31.2) ~T Left/Top max=36x14.4
Line (49.4,38.4) (65.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,45.6) ~T Left/Top max=36x14.4
Line (49.4,52.8) (65.4,52.8) stroke=#FFC88D00 ~SY
PopClip
Rectangle [L504.8 T328.2 W72 H30.4] ~LB
PushClip [L504.8 T328.2 W72 H30.4]
Text 'Gamma' at (532.8,336.2) ~T Left/Top max=36x14.4
Line (512.8,343.4) (528.8,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"two unkeyed legends"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 72.0, 44.8], [504.79999999999995, 313.8, 72.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFC88D00 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W72 H44.8] ~LB
PushClip [L41.4 T23.2 W72 H44.8]
Text 'Alpha' at (69.4,31.2) ~T Left/Top max=36x14.4
Line (49.4,38.4) (65.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,45.6) ~T Left/Top max=36x14.4
Line (49.4,52.8) (65.4,52.8) stroke=#FFC88D00 ~SY
PopClip
Rectangle [L504.8 T313.8 W72 H44.8] ~LB
PushClip [L504.8 T313.8 W72 H44.8]
Text 'Alpha' at (532.8,321.8) ~T Left/Top max=36x14.4
Line (512.8,329) (528.8,329) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,336.2) ~T Left/Top max=36x14.4
Line (512.8,343.4) (528.8,343.4) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"two outside same side"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 15.2, 72.0, 44.8], [520.0, 321.8, 72.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,320.0912) (500.1784,277.0275) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,277.0275) (500.1784,190.9) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,233.9637) (500.1784,104.7725) stroke=#FFCC0000 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T15.2 W72 H44.8] ~LB
PushClip [L520 T15.2 W72 H44.8]
Text 'Alpha' at (548,23.2) ~T Left/Top max=36x14.4
Line (528,30.4) (544,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,37.6) ~T Left/Top max=36x14.4
Line (528,44.8) (544,44.8) stroke=#FFC88D00 ~SY
PopClip
Rectangle [L520 T321.8 W72 H44.8] ~LB
PushClip [L520 T321.8 W72 H44.8]
Text 'Gamma' at (548,329.8) ~T Left/Top max=36x14.4
Line (528,337) (544,337) stroke=#FFCC0000 ~SY
Text 'Delta' at (548,344.2) ~T Left/Top max=36x14.4
Line (528,351.4) (544,351.4) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"two outside different sides"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 313.00000000000006],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 345.6],
        legend_areas: &[[520.0, 15.2, 72.0, 44.8], [33.4, 361.6, 152.0, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H313]
Line (38.0216,325.1314) (269.1,286.7735) (500.1784,248.4157) stroke=#FF4E9A06 ~SE
Line (38.0216,325.1314) (269.1,248.4157) (500.1784,171.7) stroke=#FFC88D00 ~SE
Line (38.0216,325.1314) (269.1,210.0578) (500.1784,94.9843) stroke=#FFCC0000 ~SE
Line (38.0216,325.1314) (269.1,171.7) (500.1784,18.2686) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H313] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T15.2 W72 H44.8] ~LB
PushClip [L520 T15.2 W72 H44.8]
Text 'Alpha' at (548,23.2) ~T Left/Top max=36x14.4
Line (528,30.4) (544,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,37.6) ~T Left/Top max=36x14.4
Line (528,44.8) (544,44.8) stroke=#FFC88D00 ~SY
PopClip
Rectangle [L33.4 T361.6 W152 H30.4] ~LB
PushClip [L33.4 T361.6 W152 H30.4]
Text 'Gamma' at (61.4,369.6) ~T Left/Top max=116x14.4
Line (41.4,376.8) (57.4,376.8) stroke=#FFCC0000 ~SY
Text 'Delta' at (141.4,369.6) ~T Left/Top max=36x14.4
Line (121.4,376.8) (137.4,376.8) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"full extent LeftMiddle"#,
        width: 600.0,
        height: 400.0,
        plot_area: [113.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [88.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[8.0, 170.4, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L113.4 T15.2 W471.4 H351.4]
Line (118.0216,363.1549) (349.1,305.7366) (580.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (118.0216,363.1549) (349.1,248.3183) (580.1784,133.4817) stroke=#FFC88D00 ~SE
Line (118.0216,363.1549) (349.1,190.9) (580.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L113.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L8 T170.4 W72 H59.2] ~LB
PushClip [L8 T170.4 W72 H59.2]
Text 'Alpha' at (36,178.4) ~T Left/Top max=36x14.4
Line (16,185.6) (32,185.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (36,192.8) ~T Left/Top max=36x14.4
Line (16,200) (32,200) stroke=#FFC88D00 ~SY
Text 'Gamma' at (36,207.2) ~T Left/Top max=36x14.4
Line (16,214.4) (32,214.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"full extent TopCenter"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 82.39999999999999, 551.4, 284.20000000000005],
        plot_and_axis_area: [8.0, 75.19999999999999, 584.0, 316.8],
        legend_areas: &[[264.0, 7.999999999999993, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T82.4 W551.4 H284.2]
Line (38.8059,363.8137) (309.1,317.3758) (579.3941,270.9379) stroke=#FF4E9A06 ~SE
Line (38.8059,363.8137) (309.1,270.9379) (579.3941,178.0621) stroke=#FFC88D00 ~SE
Line (38.8059,363.8137) (309.1,224.5) (579.3941,85.1863) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T82.4 W551.4 H284.2] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L264 T8 W72 H59.2] ~LB
PushClip [L264 T8 W72 H59.2]
Text 'Alpha' at (292,16) ~T Left/Top max=36x14.4
Line (272,23.2) (288,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (292,30.4) ~T Left/Top max=36x14.4
Line (272,37.6) (288,37.6) stroke=#FFC88D00 ~SY
Text 'Gamma' at (292,44.8) ~T Left/Top max=36x14.4
Line (272,52) (288,52) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"full extent BottomRight horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 313.00000000000006],
        plot_and_axis_area: [8.0, 8.0, 584.0, 345.6],
        legend_areas: &[[367.2, 361.6, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H313]
Line (38.8059,325.1314) (309.1,273.9876) (579.3941,222.8438) stroke=#FF4E9A06 ~SE
Line (38.8059,325.1314) (309.1,222.8438) (579.3941,120.5562) stroke=#FFC88D00 ~SE
Line (38.8059,325.1314) (309.1,171.7) (579.3941,18.2686) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H313] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L367.2 T361.6 W224.8 H30.4] ~LB
PushClip [L367.2 T361.6 W224.8 H30.4]
Text 'Alpha' at (395.2,369.6) ~T Left/Top max=188.8x14.4
Line (375.2,376.8) (391.2,376.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (475.2,369.6) ~T Left/Top max=108.8x14.4
Line (455.2,376.8) (471.2,376.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,369.6) ~T Left/Top max=36x14.4
Line (528,376.8) (544,376.8) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"model legend hidden"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[600.0, 15.2, 0.0, 0.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"legend hidden"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[600.0, 15.2, 0.0, 0.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"title and outside TopLeft"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 126.79999999999998, 551.4, 239.80000000000007],
        plot_and_axis_area: [8.0, 119.59999999999998, 584.0, 272.40000000000003],
        legend_areas: &[[33.4, 52.399999999999984, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T126.8 W551.4 H239.8]
Line (38.8059,364.249) (309.1,325.066) (579.3941,285.883) stroke=#FF4E9A06 ~SE
Line (38.8059,364.249) (309.1,285.883) (579.3941,207.517) stroke=#FFC88D00 ~SE
Line (38.8059,364.249) (309.1,246.7) (579.3941,129.151) stroke=#FFCC0000 ~SE
PopClip
Text 'Title' at (309.1,8) fill=#FF000000 font=Segoe UI size=18 weight=700 rot=0 Center/Top max=496.26xMAX
Text 'Sub' at (309.1,29.6) fill=#FF000000 font=Segoe UI size=14 weight=400 rot=0 Center/Top max=496.26xMAX
Rectangle [L33.4 T126.8 W551.4 H239.8] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L33.4 T52.4 W72 H59.2] ~LB
PushClip [L33.4 T52.4 W72 H59.2]
Text 'Alpha' at (61.4,60.4) ~T Left/Top max=36x14.4
Line (41.4,67.6) (57.4,67.6) stroke=#FF4E9A06 ~SY
Text 'Beta' at (61.4,74.8) ~T Left/Top max=36x14.4
Line (41.4,82) (57.4,82) stroke=#FFC88D00 ~SY
Text 'Gamma' at (61.4,89.2) ~T Left/Top max=36x14.4
Line (41.4,96.4) (57.4,96.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"title and outside RightTop view-centred"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 42.8, 471.4, 323.8],
        plot_and_axis_area: [8.0, 35.599999999999994, 503.99999999999994, 356.4],
        legend_areas: &[[520.0, 42.8, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T42.8 W471.4 H323.8]
Line (38.0216,363.4255) (269.1,310.517) (500.1784,257.6085) stroke=#FF4E9A06 ~SE
Line (38.0216,363.4255) (269.1,257.6085) (500.1784,151.7915) stroke=#FFC88D00 ~SE
Line (38.0216,363.4255) (269.1,204.7) (500.1784,45.9745) stroke=#FFCC0000 ~SE
PopClip
Text 'Title' at (300,8) fill=#FF000000 font=Segoe UI size=18 weight=700 rot=0 Center/Top max=540xMAX
Rectangle [L33.4 T42.8 W471.4 H323.8] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T42.8 W72 H59.2] ~LB
PushClip [L520 T42.8 W72 H59.2]
Text 'Alpha' at (548,50.8) ~T Left/Top max=36x14.4
Line (528,58) (544,58) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,65.2) ~T Left/Top max=36x14.4
Line (528,72.4) (544,72.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,79.6) ~T Left/Top max=36x14.4
Line (528,86.8) (544,86.8) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"no titled series"#,
        width: 600.0,
        height: 400.0,
        plot_area: [40.599999999999994, 15.2, 436.6, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 480.00000000000006, 384.0],
        legend_areas: &[[496.00000000000006, 15.2, 96.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L40.6 T15.2 W436.6 H351.4]
Line (44.8804,363.1549) (472.9196,18.6451) stroke=#FF4E9A06 ~SE
PopClip
Rectangle [L40.6 T15.2 W436.6 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L496 T15.2 W96 H44.8] ~LB
Text 'Only title' at (504,23.2) ~B Left/Top max=none
PushClip [L496 T15.2 W96 H44.8]
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"no titled series no title"#,
        width: 600.0,
        height: 400.0,
        plot_area: [40.599999999999994, 15.2, 540.6, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[600.0, 15.2, 0.0, 0.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L40.6 T15.2 W540.6 H351.4]
Line (45.9,363.1549) (575.9,18.6451) stroke=#FF4E9A06 ~SE
PopClip
Rectangle [L40.6 T15.2 W540.6 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PushClip [L600 T15.2 W0 H0]
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"multiline title item"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 88.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFC88D00 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H88] ~LB
Text 'A\nB' at (512.8,31.2) ~B Left/Top max=none
PushClip [L504.8 T23.2 W72 H88]
Text 'Two\nlines' at (532.8,60) ~T Left/Top max=36x28.8
Line (512.8,74.4) (528.8,74.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,88.8) ~T Left/Top max=36x14.4
Line (512.8,96) (528.8,96) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"model font defaults"#,
        width: 600.0,
        height: 400.0,
        plot_area: [31.0, 14.0, 555.0, 355.0],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[512.0, 22.0, 66.0, 52.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L31 T14 W555 H355]
Line (36.4412,365.5196) (308.5,278.5098) (580.5588,191.5) stroke=#FF4E9A06 ~SE
Line (36.4412,365.5196) (308.5,191.5) (580.5588,17.4804) stroke=#FFC88D00 ~SE
PopClip
Rectangle [L31 T14 W555 H355] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L512 T22 W66 H52] ~LB
Text 'T' at (520,30) fill=#FF808080 font=DF size=10 weight=700 rot=0 Left/Top max=none
PushClip [L512 T22 W66 H52]
Text 'Alpha' at (540,42) fill=#FF808080 font=DF size=10 weight=400 rot=0 Left/Top max=30x12
Line (520,48) (536,48) stroke=#FF4E9A06 ~SY
Text 'Beta' at (540,54) fill=#FF808080 font=DF size=10 weight=400 rot=0 Left/Top max=30x12
Line (520,60) (536,60) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"element font"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFC88D00 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
Text 'T' at (512.8,31.2) ~B Left/Top max=none
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Alpha' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"padded model outside right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [45.4, 17.2, 437.4, 352.40000000000003],
        plot_and_axis_area: [20.0, 10.0, 469.99999999999994, 385.0],
        legend_areas: &[[497.99999999999994, 17.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L45.4 T17.2 W437.4 H352.4]
Line (49.6882,366.1451) (264.1,308.5634) (478.5118,250.9817) stroke=#FF4E9A06 ~SE
Line (49.6882,366.1451) (264.1,250.9817) (478.5118,135.8183) stroke=#FFC88D00 ~SE
Line (49.6882,366.1451) (264.1,193.4) (478.5118,20.6549) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L45.4 T17.2 W437.4 H352.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L498 T17.2 W72 H59.2] ~LB
PushClip [L498 T17.2 W72 H59.2]
Text 'Alpha' at (526,25.2) ~T Left/Top max=36x14.4
Line (506,32.4) (522,32.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (526,39.6) ~T Left/Top max=36x14.4
Line (506,46.8) (522,46.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (526,54) ~T Left/Top max=36x14.4
Line (506,61.2) (522,61.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"plot margins fixed outside right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [58.0, 28.0, 424.0, 324.0],
        plot_and_axis_area: [8.0, 8.0, 504.0, 384.0],
        legend_areas: &[[520.0, 28.0, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L58 T28 W424 H324]
Line (62.1569,348.8235) (270,295.8824) (477.8431,242.9412) stroke=#FF4E9A06 ~SE
Line (62.1569,348.8235) (270,242.9412) (477.8431,137.0588) stroke=#FFC88D00 ~SE
Line (62.1569,348.8235) (270,190) (477.8431,31.1765) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L58 T28 W424 H324] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T28 W72 H59.2] ~LB
PushClip [L520 T28 W72 H59.2]
Text 'Alpha' at (548,36) ~T Left/Top max=36x14.4
Line (528,43.2) (544,43.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,50.4) ~T Left/Top max=36x14.4
Line (528,57.6) (544,57.6) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,64.8) ~T Left/Top max=36x14.4
Line (528,72) (544,72) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"legend margin 0 outside bottom"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 308.20000000000005],
        plot_and_axis_area: [8.0, 8.0, 584.0, 340.8],
        legend_areas: &[[33.4, 348.8, 56.0, 43.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H308.2]
Line (38.8059,320.3784) (309.1,270.019) (579.3941,219.6595) stroke=#FF4E9A06 ~SE
Line (38.8059,320.3784) (309.1,219.6595) (579.3941,118.9405) stroke=#FFC88D00 ~SE
Line (38.8059,320.3784) (309.1,169.3) (579.3941,18.2216) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H308.2] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L33.4 T348.8 W56 H43.2] ~LB
PushClip [L33.4 T348.8 W56 H43.2]
Text 'Alpha' at (53.4,348.8) ~T Left/Top max=36x14.4
Line (33.4,356) (49.4,356) stroke=#FF4E9A06 ~SY
Text 'Beta' at (53.4,363.2) ~T Left/Top max=36x14.4
Line (33.4,370.4) (49.4,370.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (53.4,377.6) ~T Left/Top max=36x14.4
Line (33.4,384.8) (49.4,384.8) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"vertical 3 inside maxwidth 30"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[546.8, 23.2, 30.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L546.8 T23.2 W30 H59.2] ~LB
PushClip [L546.8 T23.2 W30 H59.2]
Text 'Alpha' at (574.8,31.2) ~T Left/Top max=0x14.4
Line (554.8,38.4) (570.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (574.8,45.6) ~T Left/Top max=0x14.4
Line (554.8,52.8) (570.8,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (574.8,60) ~T Left/Top max=0x14.4
Line (554.8,67.2) (570.8,67.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"long title pad 2"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[383.59999999999997, 23.2, 193.2, 61.599999999999994]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L383.6 T23.2 W193.2 H61.6] ~LB
Text 'A much longer legend title' at (385.6,25.2) ~B Left/Top max=none
PushClip [L383.6 T23.2 W193.2 H61.6]
Text 'Alpha' at (405.6,39.6) ~T Left/Top max=169.2x14.4
Line (385.6,46.8) (401.6,46.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (405.6,54) ~T Left/Top max=169.2x14.4
Line (385.6,61.2) (401.6,61.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (405.6,68.4) ~T Left/Top max=169.2x14.4
Line (385.6,75.6) (401.6,75.6) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"long title pad 15"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[344.59999999999997, 23.2, 232.2, 87.6]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L344.6 T23.2 W232.2 H87.6] ~LB
Text 'A much longer legend title' at (359.6,38.2) ~B Left/Top max=none
PushClip [L344.6 T23.2 W232.2 H87.6]
Text 'Alpha' at (379.6,52.6) ~T Left/Top max=182.2x14.4
Line (359.6,59.8) (375.6,59.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (379.6,67) ~T Left/Top max=182.2x14.4
Line (359.6,74.2) (375.6,74.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (379.6,81.4) ~T Left/Top max=182.2x14.4
Line (359.6,88.6) (375.6,88.6) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"long title horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 247.2, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFC88D00 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W247.2 H44.8] ~LB
Text 'A much longer legend title here' at (49.4,31.2) ~B Left/Top max=none
PushClip [L41.4 T23.2 W247.2 H44.8]
Text 'Alpha' at (69.4,45.6) ~T Left/Top max=211.2x14.4
Line (49.4,52.8) (65.4,52.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (149.4,45.6) ~T Left/Top max=131.2x14.4
Line (129.4,52.8) (145.4,52.8) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"long title font 20"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[240.79999999999995, 23.2, 336.0, 83.19999999999999]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L240.8 T23.2 W336 H83.2] ~LB
Text 'A much longer legend title' at (248.8,31.2) fill=#FF000000 font=Segoe UI size=20 weight=700 rot=0 Left/Top max=none
PushClip [L240.8 T23.2 W336 H83.2]
Text 'Alpha' at (268.8,55.2) ~T Left/Top max=300x14.4
Line (248.8,62.4) (264.8,62.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (268.8,69.6) ~T Left/Top max=300x14.4
Line (248.8,76.8) (264.8,76.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (268.8,84) ~T Left/Top max=300x14.4
Line (248.8,91.2) (264.8,91.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"no items font 20"#,
        width: 600.0,
        height: 400.0,
        plot_area: [40.599999999999994, 15.2, 540.6, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[489.20000000000005, 23.2, 84.0, 40.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L40.6 T15.2 W540.6 H351.4]
Line (45.9,363.1549) (575.9,18.6451) stroke=#FF4E9A06 ~SE
PopClip
Rectangle [L40.6 T15.2 W540.6 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L489.2 T23.2 W84 H40] ~LB
Text 'Only title' at (497.2,31.2) fill=#FF000000 font=Segoe UI size=10 weight=700 rot=0 Left/Top max=none
PushClip [L489.2 T23.2 W84 H40]
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"no items horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [40.599999999999994, 15.2, 540.6, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[48.599999999999994, 23.2, 96.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L40.6 T15.2 W540.6 H351.4]
Line (45.9,363.1549) (575.9,18.6451) stroke=#FF4E9A06 ~SE
PopClip
Rectangle [L40.6 T15.2 W540.6 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L48.6 T23.2 W96 H44.8] ~LB
Text 'Only title' at (56.6,31.2) ~B Left/Top max=none
PushClip [L48.6 T23.2 W96 H44.8]
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups first grouped"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 102.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H102.4] ~LB
PushClip [L504.8 T23.2 W72 H102.4]
Text 'G' at (512.8,31.2) ~T Left/Top max=none
Text 'Alpha' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFC88D00 ~SY
Text 'Delta' at (532.8,74.4) ~T Left/Top max=36x14.4
Line (512.8,81.6) (528.8,81.6) stroke=#FF204A87 ~SY
Text 'H' at (512.8,88.8) ~T Left/Top max=none
Text 'Gamma' at (532.8,103.2) ~T Left/Top max=36x14.4
Line (512.8,110.4) (528.8,110.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups reverse"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 102.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H102.4] ~LB
PushClip [L504.8 T23.2 W72 H102.4]
Text 'Delta' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF204A87 ~SY
Text 'H' at (512.8,45.6) ~T Left/Top max=none
Text 'Gamma' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFCC0000 ~SY
Text 'G' at (512.8,74.4) ~T Left/Top max=none
Text 'Beta' at (532.8,88.8) ~T Left/Top max=36x14.4
Line (512.8,96) (528.8,96) stroke=#FFC88D00 ~SY
Text 'Alpha' at (532.8,103.2) ~T Left/Top max=36x14.4
Line (512.8,110.4) (528.8,110.4) stroke=#FF4E9A06 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups long name"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFC88D00 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'A long group name' at (512.8,31.2) ~T Left/Top max=none
Text 'Alpha' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups long name horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 155.2, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFC88D00 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W155.2 H30.4] ~LB
PushClip [L41.4 T23.2 W155.2 H30.4]
Text 'Gx' at (54.4,31.2) ~T Left/Top max=none
Text 'Alpha' at (93.8,31.2) ~T Left/Top max=94.8x14.4
Line (73.8,38.4) (89.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (159.8,31.2) ~T Left/Top max=28.8x14.4
Line (139.8,38.4) (155.8,38.4) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups columns"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[362.4, 23.2, 214.4, 73.6]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,341.623) (579.3941,320.0912) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,298.5593) (579.3941,233.9637) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF204A87 ~SE
Line (38.8059,363.1549) (309.1,255.4956) (579.3941,147.8363) stroke=#FFFF0000 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFFFA500 ~SE
Line (38.8059,363.1549) (309.1,212.4319) (579.3941,61.7088) stroke=#FFFFFF00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L362.4 T23.2 W214.4 H73.6] ~LB
PushClip [L362.4 T23.2 W214.4 H73.6]
Text 'One' at (370.4,31.2) ~T Left/Top max=none
Text 'Alpha' at (390.4,45.6) ~T Left/Top max=178.4x14.4
Line (370.4,52.8) (386.4,52.8) stroke=#FF4E9A06 ~SY
Text 'Beta' at (390.4,60) ~T Left/Top max=178.4x14.4
Line (370.4,67.2) (386.4,67.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (390.4,74.4) ~T Left/Top max=178.4x14.4
Line (370.4,81.6) (386.4,81.6) stroke=#FFCC0000 ~SY
Text 'Two' at (434.4,31.2) ~T Left/Top max=none
Text 'Delta' at (454.4,45.6) ~T Left/Top max=114.4x14.4
Line (434.4,52.8) (450.4,52.8) stroke=#FF204A87 ~SY
Text 'Epsilon' at (454.4,60) ~T Left/Top max=114.4x14.4
Line (434.4,67.2) (450.4,67.2) stroke=#FFFF0000 ~SY
Text 'Zeta' at (454.4,74.4) ~T Left/Top max=114.4x14.4
Line (434.4,81.6) (450.4,81.6) stroke=#FFFFA500 ~SY
Text 'Two' at (512.8,31.2) ~T Left/Top max=none
Text 'Eta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFFFFF00 ~SY
Text 'Theta' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups wrapped horizontal"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 300.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,341.623) (579.3941,320.0912) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,298.5593) (579.3941,233.9637) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF204A87 ~SE
Line (38.8059,363.1549) (309.1,255.4956) (579.3941,147.8363) stroke=#FFFF0000 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFFFA500 ~SE
Line (38.8059,363.1549) (309.1,212.4319) (579.3941,61.7088) stroke=#FFFFFF00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W300 H44.8] ~LB
PushClip [L41.4 T23.2 W300 H44.8]
Text 'One' at (61.4,31.2) ~T Left/Top max=none
Text 'Alpha' at (115,31.2) ~T Left/Top max=218.4x14.4
Line (95,38.4) (111,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (195,31.2) ~T Left/Top max=138.4x14.4
Line (175,38.4) (191,38.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (267.8,31.2) ~T Left/Top max=65.6x14.4
Line (247.8,38.4) (263.8,38.4) stroke=#FFCC0000 ~SY
Text 'Two' at (61.4,45.6) ~T Left/Top max=none
Text 'Delta' at (115,45.6) ~T Left/Top max=218.4x14.4
Line (95,52.8) (111,52.8) stroke=#FF204A87 ~SY
Text 'Epsilon' at (195,45.6) ~T Left/Top max=138.4x14.4
Line (175,52.8) (191,52.8) stroke=#FFFF0000 ~SY
Text 'Zeta' at (289.4,45.6) ~T Left/Top max=44x14.4
Line (269.4,52.8) (285.4,52.8) stroke=#FFFFA500 ~SY
Text 'Eta' at (69.4,60) ~T Left/Top max=264x14.4
Line (49.4,67.2) (65.4,67.2) stroke=#FFFFFF00 ~SY
Text 'Theta' at (135,60) ~T Left/Top max=198.4x14.4
Line (115,67.2) (131,67.2) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"groups invisible hidden"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H59.2] ~LB
PushClip [L504.8 T23.2 W72 H59.2]
Text 'Gamma' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFCC0000 ~SY
Text 'Delta' at (532.8,60) ~T Left/Top max=36x14.4
Line (512.8,67.2) (528.8,67.2) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"horizontal multiline mixed"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 203.2, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W203.2 H44.8] ~LB
PushClip [L41.4 T23.2 W203.2 H44.8]
Text 'Alpha' at (69.4,31.2) ~T Left/Top max=167.2x14.4
Line (49.4,38.4) (65.4,38.4) stroke=#FF4E9A06 ~SY
Text 'B\nb' at (149.4,31.2) ~T Left/Top max=87.2x28.8
Line (129.4,45.6) (145.4,45.6) stroke=#FFC88D00 ~SY
Text 'Gamma' at (200.6,31.2) ~T Left/Top max=36x14.4
Line (180.6,38.4) (196.6,38.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"horizontal wrapped line spacing"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 150.0, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W150 H30.4] ~LB
PushClip [L41.4 T23.2 W150 H30.4]
Text 'Alpha' at (69.4,31.2) ~T Left/Top max=114x14.4
Line (49.4,38.4) (65.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (149.4,31.2) ~T Left/Top max=34x14.4
Line (129.4,38.4) (145.4,38.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (69.4,50.6) ~T Left/Top max=114x14.4
Line (49.4,57.8) (65.4,57.8) stroke=#FFCC0000 ~SY
Text 'Delta' at (69.4,70) ~T Left/Top max=114x14.4
Line (49.4,77.2) (65.4,77.2) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"horizontal align right symbol right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 23.2, 224.8, 30.4]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T23.2 W224.8 H30.4] ~LB
PushClip [L41.4 T23.2 W224.8 H30.4]
Text 'Alpha' at (49.4,31.2) ~T Left/Top max=188.8x14.4
Line (89.4,38.4) (105.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (129.4,31.2) ~T Left/Top max=108.8x14.4
Line (162.2,38.4) (178.2,38.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (202.2,31.2) ~T Left/Top max=36x14.4
Line (242.2,38.4) (258.2,38.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"horizontal align center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[196.69999999999996, 313.8, 224.8, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,305.7366) (579.3941,248.3183) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,248.3183) (579.3941,133.4817) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L196.7 T313.8 W224.8 H44.8] ~LB
Text 'Wide title for this one' at (204.7,321.8) ~B Left/Top max=none
PushClip [L196.7 T313.8 W224.8 H44.8]
Text 'Alpha' at (224.7,336.2) ~T Left/Top max=188.8x14.4
Line (204.7,343.4) (220.7,343.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (304.7,336.2) ~T Left/Top max=108.8x14.4
Line (284.7,343.4) (300.7,343.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (377.5,336.2) ~T Left/Top max=36x14.4
Line (357.5,343.4) (373.5,343.4) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"vertical multiline column"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[398.4, 23.2, 178.4, 54.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,320.0912) (579.3941,277.0275) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFC88D00 ~SE
Line (38.8059,363.1549) (309.1,233.9637) (579.3941,104.7725) stroke=#FFCC0000 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF204A87 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L398.4 T23.2 W178.4 H54] ~LB
PushClip [L398.4 T23.2 W178.4 H54]
Text 'Alpha' at (426.4,31.2) ~T Left/Top max=142.4x14.4
Line (406.4,38.4) (422.4,38.4) stroke=#FF4E9A06 ~SY
Text 'B\nb\nbb' at (490.4,31.2) ~T Left/Top max=78.4x43.2
Line (470.4,52.8) (486.4,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FFCC0000 ~SY
Text 'Delta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FF204A87 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"avail right outside 20"#,
        width: 600.0,
        height: 400.0,
        plot_area: [40.599999999999994, 15.2, 449.79999999999995, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 489.59999999999997, 384.0],
        legend_areas: &[[505.59999999999997, 15.2, 86.4, 304.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L40.6 T15.2 W449.8 H351.4]
Line (45.0098,363.1549) (265.5,354.5422) (485.9902,345.9294) stroke=#FF4E9A06 ~SE
Line (45.0098,363.1549) (265.5,345.9294) (485.9902,328.7039) stroke=#FFC88D00 ~SE
Line (45.0098,363.1549) (265.5,337.3167) (485.9902,311.4784) stroke=#FFCC0000 ~SE
Line (45.0098,363.1549) (265.5,328.7039) (485.9902,294.2529) stroke=#FF204A87 ~SE
Line (45.0098,363.1549) (265.5,320.0912) (485.9902,277.0275) stroke=#FFFF0000 ~SE
Line (45.0098,363.1549) (265.5,311.4784) (485.9902,259.802) stroke=#FFFFA500 ~SE
Line (45.0098,363.1549) (265.5,302.8657) (485.9902,242.5765) stroke=#FFFFFF00 ~SE
Line (45.0098,363.1549) (265.5,294.2529) (485.9902,225.351) stroke=#FF008000 ~SE
Line (45.0098,363.1549) (265.5,285.6402) (485.9902,208.1255) stroke=#FF0000FF ~SE
Line (45.0098,363.1549) (265.5,277.0275) (485.9902,190.9) stroke=#FF4B0082 ~SE
Line (45.0098,363.1549) (265.5,268.4147) (485.9902,173.6745) stroke=#FFEE82EE ~SE
Line (45.0098,363.1549) (265.5,259.802) (485.9902,156.449) stroke=#FF4E9A06 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,251.1892) (485.9902,139.2235) stroke=#FFC88D00 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,242.5765) (485.9902,121.998) stroke=#FFCC0000 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,233.9637) (485.9902,104.7725) stroke=#FF204A87 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,225.351) (485.9902,87.5471) stroke=#FFFF0000 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,216.7382) (485.9902,70.3216) stroke=#FFFFA500 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,208.1255) (485.9902,53.0961) stroke=#FFFFFF00 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,199.5127) (485.9902,35.8706) stroke=#FF008000 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,190.9) (485.9902,18.6451) stroke=#FF0000FF t=2 Automatic dash[4,1] Bevel
PopClip
Rectangle [L40.6 T15.2 W449.8 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L505.6 T15.2 W86.4 H304] ~LB
PushClip [L505.6 T15.2 W86.4 H304]
Text 'Alpha' at (533.6,23.2) ~T Left/Top max=50.4x14.4
Line (513.6,30.4) (529.6,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (533.6,37.6) ~T Left/Top max=50.4x14.4
Line (513.6,44.8) (529.6,44.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (533.6,52) ~T Left/Top max=50.4x14.4
Line (513.6,59.2) (529.6,59.2) stroke=#FFCC0000 ~SY
Text 'Delta' at (533.6,66.4) ~T Left/Top max=50.4x14.4
Line (513.6,73.6) (529.6,73.6) stroke=#FF204A87 ~SY
Text 'Epsilon' at (533.6,80.8) ~T Left/Top max=50.4x14.4
Line (513.6,88) (529.6,88) stroke=#FFFF0000 ~SY
Text 'Zeta' at (533.6,95.2) ~T Left/Top max=50.4x14.4
Line (513.6,102.4) (529.6,102.4) stroke=#FFFFA500 ~SY
Text 'Eta' at (533.6,109.6) ~T Left/Top max=50.4x14.4
Line (513.6,116.8) (529.6,116.8) stroke=#FFFFFF00 ~SY
Text 'Theta' at (533.6,124) ~T Left/Top max=50.4x14.4
Line (513.6,131.2) (529.6,131.2) stroke=#FF008000 ~SY
Text 'S8' at (533.6,138.4) ~T Left/Top max=50.4x14.4
Line (513.6,145.6) (529.6,145.6) stroke=#FF0000FF ~SY
Text 'S9' at (533.6,152.8) ~T Left/Top max=50.4x14.4
Line (513.6,160) (529.6,160) stroke=#FF4B0082 ~SY
Text 'S10' at (533.6,167.2) ~T Left/Top max=50.4x14.4
Line (513.6,174.4) (529.6,174.4) stroke=#FFEE82EE ~SY
Text 'S11' at (533.6,181.6) ~T Left/Top max=50.4x14.4
Line (513.6,188.8) (529.6,188.8) stroke=#FF4E9A06 t=2 Automatic dash[4,1] Miter
Text 'S12' at (533.6,196) ~T Left/Top max=50.4x14.4
Line (513.6,203.2) (529.6,203.2) stroke=#FFC88D00 t=2 Automatic dash[4,1] Miter
Text 'S13' at (533.6,210.4) ~T Left/Top max=50.4x14.4
Line (513.6,217.6) (529.6,217.6) stroke=#FFCC0000 t=2 Automatic dash[4,1] Miter
Text 'S14' at (533.6,224.8) ~T Left/Top max=50.4x14.4
Line (513.6,232) (529.6,232) stroke=#FF204A87 t=2 Automatic dash[4,1] Miter
Text 'S15' at (533.6,239.2) ~T Left/Top max=50.4x14.4
Line (513.6,246.4) (529.6,246.4) stroke=#FFFF0000 t=2 Automatic dash[4,1] Miter
Text 'S16' at (533.6,253.6) ~T Left/Top max=50.4x14.4
Line (513.6,260.8) (529.6,260.8) stroke=#FFFFA500 t=2 Automatic dash[4,1] Miter
Text 'S17' at (533.6,268) ~T Left/Top max=50.4x14.4
Line (513.6,275.2) (529.6,275.2) stroke=#FFFFFF00 t=2 Automatic dash[4,1] Miter
Text 'S18' at (533.6,282.4) ~T Left/Top max=50.4x14.4
Line (513.6,289.6) (529.6,289.6) stroke=#FF008000 t=2 Automatic dash[4,1] Miter
Text 'S19' at (533.6,296.8) ~T Left/Top max=50.4x14.4
Line (513.6,304) (529.6,304) stroke=#FF0000FF t=2 Automatic dash[4,1] Miter
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"avail right outside 20 x title"#,
        width: 600.0,
        height: 400.0,
        plot_area: [40.599999999999994, 42.8, 449.79999999999995, 305.4],
        plot_and_axis_area: [8.0, 35.599999999999994, 489.59999999999997, 356.4],
        legend_areas: &[[505.59999999999997, 42.8, 86.4, 304.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
Text 'X axis title' at (265.5,388) ~T Center/Bottom max=404.82xMAX
PushClip [L40.6 T42.8 W449.8 H305.4]
Line (45.0098,345.2059) (265.5,337.7206) (485.9902,330.2353) stroke=#FF4E9A06 ~SE
Line (45.0098,345.2059) (265.5,330.2353) (485.9902,315.2647) stroke=#FFC88D00 ~SE
Line (45.0098,345.2059) (265.5,322.75) (485.9902,300.2941) stroke=#FFCC0000 ~SE
Line (45.0098,345.2059) (265.5,315.2647) (485.9902,285.3235) stroke=#FF204A87 ~SE
Line (45.0098,345.2059) (265.5,307.7794) (485.9902,270.3529) stroke=#FFFF0000 ~SE
Line (45.0098,345.2059) (265.5,300.2941) (485.9902,255.3824) stroke=#FFFFA500 ~SE
Line (45.0098,345.2059) (265.5,292.8088) (485.9902,240.4118) stroke=#FFFFFF00 ~SE
Line (45.0098,345.2059) (265.5,285.3235) (485.9902,225.4412) stroke=#FF008000 ~SE
Line (45.0098,345.2059) (265.5,277.8382) (485.9902,210.4706) stroke=#FF0000FF ~SE
Line (45.0098,345.2059) (265.5,270.3529) (485.9902,195.5) stroke=#FF4B0082 ~SE
Line (45.0098,345.2059) (265.5,262.8676) (485.9902,180.5294) stroke=#FFEE82EE ~SE
Line (45.0098,345.2059) (265.5,255.3824) (485.9902,165.5588) stroke=#FF4E9A06 t=2 Automatic dash[4,1] Bevel
Line (45.0098,345.2059) (265.5,247.8971) (485.9902,150.5882) stroke=#FFC88D00 t=2 Automatic dash[4,1] Bevel
Line (45.0098,345.2059) (265.5,240.4118) (485.9902,135.6176) stroke=#FFCC0000 t=2 Automatic dash[4,1] Bevel
Line (45.0098,345.2059) (265.5,232.9265) (485.9902,120.6471) stroke=#FF204A87 t=2 Automatic dash[4,1] Bevel
Line (45.0098,345.2059) (265.5,225.4412) (485.9902,105.6765) stroke=#FFFF0000 t=2 Automatic dash[4,1] Bevel
Line (45.0098,345.2059) (265.5,217.9559) (485.9902,90.7059) stroke=#FFFFA500 t=2 Automatic dash[4,1] Bevel
Line (45.0098,345.2059) (265.5,210.4706) (485.9902,75.7353) stroke=#FFFFFF00 t=2 Automatic dash[4,1] Bevel
Line (45.0098,345.2059) (265.5,202.9853) (485.9902,60.7647) stroke=#FF008000 t=2 Automatic dash[4,1] Bevel
Line (45.0098,345.2059) (265.5,195.5) (485.9902,45.7941) stroke=#FF0000FF t=2 Automatic dash[4,1] Bevel
PopClip
Text 'T' at (265.5,8) fill=#FF000000 font=Segoe UI size=18 weight=700 rot=0 Center/Top max=404.82xMAX
Rectangle [L40.6 T42.8 W449.8 H305.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L505.6 T42.8 W86.4 H304] ~LB
PushClip [L505.6 T42.8 W86.4 H304]
Text 'Alpha' at (533.6,50.8) ~T Left/Top max=50.4x14.4
Line (513.6,58) (529.6,58) stroke=#FF4E9A06 ~SY
Text 'Beta' at (533.6,65.2) ~T Left/Top max=50.4x14.4
Line (513.6,72.4) (529.6,72.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (533.6,79.6) ~T Left/Top max=50.4x14.4
Line (513.6,86.8) (529.6,86.8) stroke=#FFCC0000 ~SY
Text 'Delta' at (533.6,94) ~T Left/Top max=50.4x14.4
Line (513.6,101.2) (529.6,101.2) stroke=#FF204A87 ~SY
Text 'Epsilon' at (533.6,108.4) ~T Left/Top max=50.4x14.4
Line (513.6,115.6) (529.6,115.6) stroke=#FFFF0000 ~SY
Text 'Zeta' at (533.6,122.8) ~T Left/Top max=50.4x14.4
Line (513.6,130) (529.6,130) stroke=#FFFFA500 ~SY
Text 'Eta' at (533.6,137.2) ~T Left/Top max=50.4x14.4
Line (513.6,144.4) (529.6,144.4) stroke=#FFFFFF00 ~SY
Text 'Theta' at (533.6,151.6) ~T Left/Top max=50.4x14.4
Line (513.6,158.8) (529.6,158.8) stroke=#FF008000 ~SY
Text 'S8' at (533.6,166) ~T Left/Top max=50.4x14.4
Line (513.6,173.2) (529.6,173.2) stroke=#FF0000FF ~SY
Text 'S9' at (533.6,180.4) ~T Left/Top max=50.4x14.4
Line (513.6,187.6) (529.6,187.6) stroke=#FF4B0082 ~SY
Text 'S10' at (533.6,194.8) ~T Left/Top max=50.4x14.4
Line (513.6,202) (529.6,202) stroke=#FFEE82EE ~SY
Text 'S11' at (533.6,209.2) ~T Left/Top max=50.4x14.4
Line (513.6,216.4) (529.6,216.4) stroke=#FF4E9A06 t=2 Automatic dash[4,1] Miter
Text 'S12' at (533.6,223.6) ~T Left/Top max=50.4x14.4
Line (513.6,230.8) (529.6,230.8) stroke=#FFC88D00 t=2 Automatic dash[4,1] Miter
Text 'S13' at (533.6,238) ~T Left/Top max=50.4x14.4
Line (513.6,245.2) (529.6,245.2) stroke=#FFCC0000 t=2 Automatic dash[4,1] Miter
Text 'S14' at (533.6,252.4) ~T Left/Top max=50.4x14.4
Line (513.6,259.6) (529.6,259.6) stroke=#FF204A87 t=2 Automatic dash[4,1] Miter
Text 'S15' at (533.6,266.8) ~T Left/Top max=50.4x14.4
Line (513.6,274) (529.6,274) stroke=#FFFF0000 t=2 Automatic dash[4,1] Miter
Text 'S16' at (533.6,281.2) ~T Left/Top max=50.4x14.4
Line (513.6,288.4) (529.6,288.4) stroke=#FFFFA500 t=2 Automatic dash[4,1] Miter
Text 'S17' at (533.6,295.6) ~T Left/Top max=50.4x14.4
Line (513.6,302.8) (529.6,302.8) stroke=#FFFFFF00 t=2 Automatic dash[4,1] Miter
Text 'S18' at (533.6,310) ~T Left/Top max=50.4x14.4
Line (513.6,317.2) (529.6,317.2) stroke=#FF008000 t=2 Automatic dash[4,1] Miter
Text 'S19' at (533.6,324.4) ~T Left/Top max=50.4x14.4
Line (513.6,331.6) (529.6,331.6) stroke=#FF0000FF t=2 Automatic dash[4,1] Miter
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"avail right outside 20 full"#,
        width: 600.0,
        height: 400.0,
        plot_area: [40.599999999999994, 15.2, 449.79999999999995, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 489.59999999999997, 384.0],
        legend_areas: &[[505.59999999999997, 8.0, 86.4, 304.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L40.6 T15.2 W449.8 H351.4]
Line (45.0098,363.1549) (265.5,354.5422) (485.9902,345.9294) stroke=#FF4E9A06 ~SE
Line (45.0098,363.1549) (265.5,345.9294) (485.9902,328.7039) stroke=#FFC88D00 ~SE
Line (45.0098,363.1549) (265.5,337.3167) (485.9902,311.4784) stroke=#FFCC0000 ~SE
Line (45.0098,363.1549) (265.5,328.7039) (485.9902,294.2529) stroke=#FF204A87 ~SE
Line (45.0098,363.1549) (265.5,320.0912) (485.9902,277.0275) stroke=#FFFF0000 ~SE
Line (45.0098,363.1549) (265.5,311.4784) (485.9902,259.802) stroke=#FFFFA500 ~SE
Line (45.0098,363.1549) (265.5,302.8657) (485.9902,242.5765) stroke=#FFFFFF00 ~SE
Line (45.0098,363.1549) (265.5,294.2529) (485.9902,225.351) stroke=#FF008000 ~SE
Line (45.0098,363.1549) (265.5,285.6402) (485.9902,208.1255) stroke=#FF0000FF ~SE
Line (45.0098,363.1549) (265.5,277.0275) (485.9902,190.9) stroke=#FF4B0082 ~SE
Line (45.0098,363.1549) (265.5,268.4147) (485.9902,173.6745) stroke=#FFEE82EE ~SE
Line (45.0098,363.1549) (265.5,259.802) (485.9902,156.449) stroke=#FF4E9A06 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,251.1892) (485.9902,139.2235) stroke=#FFC88D00 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,242.5765) (485.9902,121.998) stroke=#FFCC0000 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,233.9637) (485.9902,104.7725) stroke=#FF204A87 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,225.351) (485.9902,87.5471) stroke=#FFFF0000 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,216.7382) (485.9902,70.3216) stroke=#FFFFA500 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,208.1255) (485.9902,53.0961) stroke=#FFFFFF00 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,199.5127) (485.9902,35.8706) stroke=#FF008000 t=2 Automatic dash[4,1] Bevel
Line (45.0098,363.1549) (265.5,190.9) (485.9902,18.6451) stroke=#FF0000FF t=2 Automatic dash[4,1] Bevel
PopClip
Rectangle [L40.6 T15.2 W449.8 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L505.6 T8 W86.4 H304] ~LB
PushClip [L505.6 T8 W86.4 H304]
Text 'Alpha' at (533.6,16) ~T Left/Top max=50.4x14.4
Line (513.6,23.2) (529.6,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (533.6,30.4) ~T Left/Top max=50.4x14.4
Line (513.6,37.6) (529.6,37.6) stroke=#FFC88D00 ~SY
Text 'Gamma' at (533.6,44.8) ~T Left/Top max=50.4x14.4
Line (513.6,52) (529.6,52) stroke=#FFCC0000 ~SY
Text 'Delta' at (533.6,59.2) ~T Left/Top max=50.4x14.4
Line (513.6,66.4) (529.6,66.4) stroke=#FF204A87 ~SY
Text 'Epsilon' at (533.6,73.6) ~T Left/Top max=50.4x14.4
Line (513.6,80.8) (529.6,80.8) stroke=#FFFF0000 ~SY
Text 'Zeta' at (533.6,88) ~T Left/Top max=50.4x14.4
Line (513.6,95.2) (529.6,95.2) stroke=#FFFFA500 ~SY
Text 'Eta' at (533.6,102.4) ~T Left/Top max=50.4x14.4
Line (513.6,109.6) (529.6,109.6) stroke=#FFFFFF00 ~SY
Text 'Theta' at (533.6,116.8) ~T Left/Top max=50.4x14.4
Line (513.6,124) (529.6,124) stroke=#FF008000 ~SY
Text 'S8' at (533.6,131.2) ~T Left/Top max=50.4x14.4
Line (513.6,138.4) (529.6,138.4) stroke=#FF0000FF ~SY
Text 'S9' at (533.6,145.6) ~T Left/Top max=50.4x14.4
Line (513.6,152.8) (529.6,152.8) stroke=#FF4B0082 ~SY
Text 'S10' at (533.6,160) ~T Left/Top max=50.4x14.4
Line (513.6,167.2) (529.6,167.2) stroke=#FFEE82EE ~SY
Text 'S11' at (533.6,174.4) ~T Left/Top max=50.4x14.4
Line (513.6,181.6) (529.6,181.6) stroke=#FF4E9A06 t=2 Automatic dash[4,1] Miter
Text 'S12' at (533.6,188.8) ~T Left/Top max=50.4x14.4
Line (513.6,196) (529.6,196) stroke=#FFC88D00 t=2 Automatic dash[4,1] Miter
Text 'S13' at (533.6,203.2) ~T Left/Top max=50.4x14.4
Line (513.6,210.4) (529.6,210.4) stroke=#FFCC0000 t=2 Automatic dash[4,1] Miter
Text 'S14' at (533.6,217.6) ~T Left/Top max=50.4x14.4
Line (513.6,224.8) (529.6,224.8) stroke=#FF204A87 t=2 Automatic dash[4,1] Miter
Text 'S15' at (533.6,232) ~T Left/Top max=50.4x14.4
Line (513.6,239.2) (529.6,239.2) stroke=#FFFF0000 t=2 Automatic dash[4,1] Miter
Text 'S16' at (533.6,246.4) ~T Left/Top max=50.4x14.4
Line (513.6,253.6) (529.6,253.6) stroke=#FFFFA500 t=2 Automatic dash[4,1] Miter
Text 'S17' at (533.6,260.8) ~T Left/Top max=50.4x14.4
Line (513.6,268) (529.6,268) stroke=#FFFFFF00 t=2 Automatic dash[4,1] Miter
Text 'S18' at (533.6,275.2) ~T Left/Top max=50.4x14.4
Line (513.6,282.4) (529.6,282.4) stroke=#FF008000 t=2 Automatic dash[4,1] Miter
Text 'S19' at (533.6,289.6) ~T Left/Top max=50.4x14.4
Line (513.6,296.8) (529.6,296.8) stroke=#FF0000FF t=2 Automatic dash[4,1] Miter
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"avail right inside 20"#,
        width: 600.0,
        height: 400.0,
        plot_area: [40.599999999999994, 15.2, 544.1999999999999, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[490.4, 23.2, 86.4, 304.0]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L40.6 T15.2 W544.2 H351.4]
Line (45.9353,363.1549) (312.7,354.5422) (579.4647,345.9294) stroke=#FF4E9A06 ~SE
Line (45.9353,363.1549) (312.7,345.9294) (579.4647,328.7039) stroke=#FFC88D00 ~SE
Line (45.9353,363.1549) (312.7,337.3167) (579.4647,311.4784) stroke=#FFCC0000 ~SE
Line (45.9353,363.1549) (312.7,328.7039) (579.4647,294.2529) stroke=#FF204A87 ~SE
Line (45.9353,363.1549) (312.7,320.0912) (579.4647,277.0275) stroke=#FFFF0000 ~SE
Line (45.9353,363.1549) (312.7,311.4784) (579.4647,259.802) stroke=#FFFFA500 ~SE
Line (45.9353,363.1549) (312.7,302.8657) (579.4647,242.5765) stroke=#FFFFFF00 ~SE
Line (45.9353,363.1549) (312.7,294.2529) (579.4647,225.351) stroke=#FF008000 ~SE
Line (45.9353,363.1549) (312.7,285.6402) (579.4647,208.1255) stroke=#FF0000FF ~SE
Line (45.9353,363.1549) (312.7,277.0275) (579.4647,190.9) stroke=#FF4B0082 ~SE
Line (45.9353,363.1549) (312.7,268.4147) (579.4647,173.6745) stroke=#FFEE82EE ~SE
Line (45.9353,363.1549) (312.7,259.802) (579.4647,156.449) stroke=#FF4E9A06 t=2 Automatic dash[4,1] Bevel
Line (45.9353,363.1549) (312.7,251.1892) (579.4647,139.2235) stroke=#FFC88D00 t=2 Automatic dash[4,1] Bevel
Line (45.9353,363.1549) (312.7,242.5765) (579.4647,121.998) stroke=#FFCC0000 t=2 Automatic dash[4,1] Bevel
Line (45.9353,363.1549) (312.7,233.9637) (579.4647,104.7725) stroke=#FF204A87 t=2 Automatic dash[4,1] Bevel
Line (45.9353,363.1549) (312.7,225.351) (579.4647,87.5471) stroke=#FFFF0000 t=2 Automatic dash[4,1] Bevel
Line (45.9353,363.1549) (312.7,216.7382) (579.4647,70.3216) stroke=#FFFFA500 t=2 Automatic dash[4,1] Bevel
Line (45.9353,363.1549) (312.7,208.1255) (579.4647,53.0961) stroke=#FFFFFF00 t=2 Automatic dash[4,1] Bevel
Line (45.9353,363.1549) (312.7,199.5127) (579.4647,35.8706) stroke=#FF008000 t=2 Automatic dash[4,1] Bevel
Line (45.9353,363.1549) (312.7,190.9) (579.4647,18.6451) stroke=#FF0000FF t=2 Automatic dash[4,1] Bevel
PopClip
Rectangle [L40.6 T15.2 W544.2 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L490.4 T23.2 W86.4 H304] ~LB
PushClip [L490.4 T23.2 W86.4 H304]
Text 'Alpha' at (518.4,31.2) ~T Left/Top max=50.4x14.4
Line (498.4,38.4) (514.4,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (518.4,45.6) ~T Left/Top max=50.4x14.4
Line (498.4,52.8) (514.4,52.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (518.4,60) ~T Left/Top max=50.4x14.4
Line (498.4,67.2) (514.4,67.2) stroke=#FFCC0000 ~SY
Text 'Delta' at (518.4,74.4) ~T Left/Top max=50.4x14.4
Line (498.4,81.6) (514.4,81.6) stroke=#FF204A87 ~SY
Text 'Epsilon' at (518.4,88.8) ~T Left/Top max=50.4x14.4
Line (498.4,96) (514.4,96) stroke=#FFFF0000 ~SY
Text 'Zeta' at (518.4,103.2) ~T Left/Top max=50.4x14.4
Line (498.4,110.4) (514.4,110.4) stroke=#FFFFA500 ~SY
Text 'Eta' at (518.4,117.6) ~T Left/Top max=50.4x14.4
Line (498.4,124.8) (514.4,124.8) stroke=#FFFFFF00 ~SY
Text 'Theta' at (518.4,132) ~T Left/Top max=50.4x14.4
Line (498.4,139.2) (514.4,139.2) stroke=#FF008000 ~SY
Text 'S8' at (518.4,146.4) ~T Left/Top max=50.4x14.4
Line (498.4,153.6) (514.4,153.6) stroke=#FF0000FF ~SY
Text 'S9' at (518.4,160.8) ~T Left/Top max=50.4x14.4
Line (498.4,168) (514.4,168) stroke=#FF4B0082 ~SY
Text 'S10' at (518.4,175.2) ~T Left/Top max=50.4x14.4
Line (498.4,182.4) (514.4,182.4) stroke=#FFEE82EE ~SY
Text 'S11' at (518.4,189.6) ~T Left/Top max=50.4x14.4
Line (498.4,196.8) (514.4,196.8) stroke=#FF4E9A06 t=2 Automatic dash[4,1] Miter
Text 'S12' at (518.4,204) ~T Left/Top max=50.4x14.4
Line (498.4,211.2) (514.4,211.2) stroke=#FFC88D00 t=2 Automatic dash[4,1] Miter
Text 'S13' at (518.4,218.4) ~T Left/Top max=50.4x14.4
Line (498.4,225.6) (514.4,225.6) stroke=#FFCC0000 t=2 Automatic dash[4,1] Miter
Text 'S14' at (518.4,232.8) ~T Left/Top max=50.4x14.4
Line (498.4,240) (514.4,240) stroke=#FF204A87 t=2 Automatic dash[4,1] Miter
Text 'S15' at (518.4,247.2) ~T Left/Top max=50.4x14.4
Line (498.4,254.4) (514.4,254.4) stroke=#FFFF0000 t=2 Automatic dash[4,1] Miter
Text 'S16' at (518.4,261.6) ~T Left/Top max=50.4x14.4
Line (498.4,268.8) (514.4,268.8) stroke=#FFFFA500 t=2 Automatic dash[4,1] Miter
Text 'S17' at (518.4,276) ~T Left/Top max=50.4x14.4
Line (498.4,283.2) (514.4,283.2) stroke=#FFFFFF00 t=2 Automatic dash[4,1] Miter
Text 'S18' at (518.4,290.4) ~T Left/Top max=50.4x14.4
Line (498.4,297.6) (514.4,297.6) stroke=#FF008000 t=2 Automatic dash[4,1] Miter
Text 'S19' at (518.4,304.8) ~T Left/Top max=50.4x14.4
Line (498.4,312) (514.4,312) stroke=#FF0000FF t=2 Automatic dash[4,1] Miter
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"avail top outside 8 wide y"#,
        width: 450.0,
        height: 300.0,
        plot_area: [95.0, 68.0, 339.8, 198.60000000000002],
        plot_and_axis_area: [8.0, 60.8, 434.0, 231.20000000000002],
        legend_areas: &[[112.49999999999997, 8.0, 304.8, 44.8]],
        calls: r#"PushClip [L0 T0 W450 H300]
Text 'Y axis with a title' at (12,167.3) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Center/Top max=178.74xMAX
PushClip [L95 T68 W339.8 H198.6]
Line (98.3314,264.6529) (264.9,252.4838) (431.4686,240.3147) stroke=#FF4E9A06 ~SE
Line (98.3314,264.6529) (264.9,240.3147) (431.4686,215.9765) stroke=#FFC88D00 ~SE
Line (98.3314,264.6529) (264.9,228.1456) (431.4686,191.6382) stroke=#FFCC0000 ~SE
Line (98.3314,264.6529) (264.9,215.9765) (431.4686,167.3) stroke=#FF204A87 ~SE
Line (98.3314,264.6529) (264.9,203.8074) (431.4686,142.9618) stroke=#FFFF0000 ~SE
Line (98.3314,264.6529) (264.9,191.6382) (431.4686,118.6235) stroke=#FFFFA500 ~SE
Line (98.3314,264.6529) (264.9,179.4691) (431.4686,94.2853) stroke=#FFFFFF00 ~SE
Line (98.3314,264.6529) (264.9,167.3) (431.4686,69.9471) stroke=#FF008000 ~SE
PopClip
Rectangle [L95 T68 W339.8 H198.6] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L112.5 T8 W304.8 H44.8] ~LB
PushClip [L112.5 T8 W304.8 H44.8]
Text 'Alpha' at (140.5,16) ~T Left/Top max=268.8x14.4
Line (120.5,23.2) (136.5,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (220.5,16) ~T Left/Top max=188.8x14.4
Line (200.5,23.2) (216.5,23.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (293.3,16) ~T Left/Top max=116x14.4
Line (273.3,23.2) (289.3,23.2) stroke=#FFCC0000 ~SY
Text 'Delta' at (373.3,16) ~T Left/Top max=36x14.4
Line (353.3,23.2) (369.3,23.2) stroke=#FF204A87 ~SY
Text 'Epsilon' at (140.5,30.4) ~T Left/Top max=268.8x14.4
Line (120.5,37.6) (136.5,37.6) stroke=#FFFF0000 ~SY
Text 'Zeta' at (234.9,30.4) ~T Left/Top max=174.4x14.4
Line (214.9,37.6) (230.9,37.6) stroke=#FFFFA500 ~SY
Text 'Eta' at (307.7,30.4) ~T Left/Top max=101.6x14.4
Line (287.7,37.6) (303.7,37.6) stroke=#FFFFFF00 ~SY
Text 'Theta' at (373.3,30.4) ~T Left/Top max=36x14.4
Line (353.3,37.6) (369.3,37.6) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"avail top outside 8 wide y full"#,
        width: 450.0,
        height: 300.0,
        plot_area: [95.0, 68.0, 339.8, 198.60000000000002],
        plot_and_axis_area: [8.0, 60.8, 434.0, 231.20000000000002],
        legend_areas: &[[25.399999999999977, 8.0, 399.20000000000005, 44.8]],
        calls: r#"PushClip [L0 T0 W450 H300]
Text 'Y axis with a title' at (12,167.3) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Center/Top max=178.74xMAX
PushClip [L95 T68 W339.8 H198.6]
Line (98.3314,264.6529) (264.9,252.4838) (431.4686,240.3147) stroke=#FF4E9A06 ~SE
Line (98.3314,264.6529) (264.9,240.3147) (431.4686,215.9765) stroke=#FFC88D00 ~SE
Line (98.3314,264.6529) (264.9,228.1456) (431.4686,191.6382) stroke=#FFCC0000 ~SE
Line (98.3314,264.6529) (264.9,215.9765) (431.4686,167.3) stroke=#FF204A87 ~SE
Line (98.3314,264.6529) (264.9,203.8074) (431.4686,142.9618) stroke=#FFFF0000 ~SE
Line (98.3314,264.6529) (264.9,191.6382) (431.4686,118.6235) stroke=#FFFFA500 ~SE
Line (98.3314,264.6529) (264.9,179.4691) (431.4686,94.2853) stroke=#FFFFFF00 ~SE
Line (98.3314,264.6529) (264.9,167.3) (431.4686,69.9471) stroke=#FF008000 ~SE
PopClip
Rectangle [L95 T68 W339.8 H198.6] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L25.4 T8 W399.2 H44.8] ~LB
PushClip [L25.4 T8 W399.2 H44.8]
Text 'Alpha' at (53.4,16) ~T Left/Top max=363.2x14.4
Line (33.4,23.2) (49.4,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (133.4,16) ~T Left/Top max=283.2x14.4
Line (113.4,23.2) (129.4,23.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (206.2,16) ~T Left/Top max=210.4x14.4
Line (186.2,23.2) (202.2,23.2) stroke=#FFCC0000 ~SY
Text 'Delta' at (286.2,16) ~T Left/Top max=130.4x14.4
Line (266.2,23.2) (282.2,23.2) stroke=#FF204A87 ~SY
Text 'Epsilon' at (366.2,16) ~T Left/Top max=50.4x14.4
Line (346.2,23.2) (362.2,23.2) stroke=#FFFF0000 ~SY
Text 'Zeta' at (53.4,30.4) ~T Left/Top max=363.2x14.4
Line (33.4,37.6) (49.4,37.6) stroke=#FFFFA500 ~SY
Text 'Eta' at (126.2,30.4) ~T Left/Top max=290.4x14.4
Line (106.2,37.6) (122.2,37.6) stroke=#FFFFFF00 ~SY
Text 'Theta' at (191.8,30.4) ~T Left/Top max=224.8x14.4
Line (171.8,37.6) (187.8,37.6) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"avail top inside 8"#,
        width: 450.0,
        height: 300.0,
        plot_area: [33.4, 15.2, 401.40000000000003, 251.4],
        plot_and_axis_area: [8.0, 8.0, 434.0, 284.0],
        legend_areas: &[[81.69999999999999, 23.2, 304.8, 44.8]],
        calls: r#"PushClip [L0 T0 W450 H300]
PushClip [L33.4 T15.2 W401.4 H251.4]
Line (37.3353,264.1353) (234.1,248.7309) (430.8647,233.3265) stroke=#FF4E9A06 ~SE
Line (37.3353,264.1353) (234.1,233.3265) (430.8647,202.5176) stroke=#FFC88D00 ~SE
Line (37.3353,264.1353) (234.1,217.9221) (430.8647,171.7088) stroke=#FFCC0000 ~SE
Line (37.3353,264.1353) (234.1,202.5176) (430.8647,140.9) stroke=#FF204A87 ~SE
Line (37.3353,264.1353) (234.1,187.1132) (430.8647,110.0912) stroke=#FFFF0000 ~SE
Line (37.3353,264.1353) (234.1,171.7088) (430.8647,79.2824) stroke=#FFFFA500 ~SE
Line (37.3353,264.1353) (234.1,156.3044) (430.8647,48.4735) stroke=#FFFFFF00 ~SE
Line (37.3353,264.1353) (234.1,140.9) (430.8647,17.6647) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T15.2 W401.4 H251.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L81.7 T23.2 W304.8 H44.8] ~LB
PushClip [L81.7 T23.2 W304.8 H44.8]
Text 'Alpha' at (109.7,31.2) ~T Left/Top max=268.8x14.4
Line (89.7,38.4) (105.7,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (189.7,31.2) ~T Left/Top max=188.8x14.4
Line (169.7,38.4) (185.7,38.4) stroke=#FFC88D00 ~SY
Text 'Gamma' at (262.5,31.2) ~T Left/Top max=116x14.4
Line (242.5,38.4) (258.5,38.4) stroke=#FFCC0000 ~SY
Text 'Delta' at (342.5,31.2) ~T Left/Top max=36x14.4
Line (322.5,38.4) (338.5,38.4) stroke=#FF204A87 ~SY
Text 'Epsilon' at (109.7,45.6) ~T Left/Top max=268.8x14.4
Line (89.7,52.8) (105.7,52.8) stroke=#FFFF0000 ~SY
Text 'Zeta' at (204.1,45.6) ~T Left/Top max=174.4x14.4
Line (184.1,52.8) (200.1,52.8) stroke=#FFFFA500 ~SY
Text 'Eta' at (276.9,45.6) ~T Left/Top max=101.6x14.4
Line (256.9,52.8) (272.9,52.8) stroke=#FFFFFF00 ~SY
Text 'Theta' at (342.5,45.6) ~T Left/Top max=36x14.4
Line (322.5,52.8) (338.5,52.8) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"avail top and right outside"#,
        width: 450.0,
        height: 300.0,
        plot_area: [33.4, 68.0, 307.0, 198.60000000000002],
        plot_and_axis_area: [8.0, 60.8, 339.59999999999997, 231.20000000000002],
        legend_areas: &[[34.49999999999997, 8.0, 304.8, 44.8], [355.59999999999997, 68.0, 86.4, 131.20000000000002]],
        calls: r#"PushClip [L0 T0 W450 H300]
PushClip [L33.4 T68 W307 H198.6]
Line (36.4098,264.6529) (186.9,252.4838) (337.3902,240.3147) stroke=#FF4E9A06 ~SE
Line (36.4098,264.6529) (186.9,240.3147) (337.3902,215.9765) stroke=#FFC88D00 ~SE
Line (36.4098,264.6529) (186.9,228.1456) (337.3902,191.6382) stroke=#FFCC0000 ~SE
Line (36.4098,264.6529) (186.9,215.9765) (337.3902,167.3) stroke=#FF204A87 ~SE
Line (36.4098,264.6529) (186.9,203.8074) (337.3902,142.9618) stroke=#FFFF0000 ~SE
Line (36.4098,264.6529) (186.9,191.6382) (337.3902,118.6235) stroke=#FFFFA500 ~SE
Line (36.4098,264.6529) (186.9,179.4691) (337.3902,94.2853) stroke=#FFFFFF00 ~SE
Line (36.4098,264.6529) (186.9,167.3) (337.3902,69.9471) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T68 W307 H198.6] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L34.5 T8 W304.8 H44.8] ~LB
PushClip [L34.5 T8 W304.8 H44.8]
Text 'Alpha' at (62.5,16) ~T Left/Top max=268.8x14.4
Line (42.5,23.2) (58.5,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (142.5,16) ~T Left/Top max=188.8x14.4
Line (122.5,23.2) (138.5,23.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (215.3,16) ~T Left/Top max=116x14.4
Line (195.3,23.2) (211.3,23.2) stroke=#FFCC0000 ~SY
Text 'Delta' at (295.3,16) ~T Left/Top max=36x14.4
Line (275.3,23.2) (291.3,23.2) stroke=#FF204A87 ~SY
Text 'Epsilon' at (62.5,30.4) ~T Left/Top max=268.8x14.4
Line (42.5,37.6) (58.5,37.6) stroke=#FFFF0000 ~SY
Text 'Zeta' at (156.9,30.4) ~T Left/Top max=174.4x14.4
Line (136.9,37.6) (152.9,37.6) stroke=#FFFFA500 ~SY
Text 'Eta' at (229.7,30.4) ~T Left/Top max=101.6x14.4
Line (209.7,37.6) (225.7,37.6) stroke=#FFFFFF00 ~SY
Text 'Theta' at (295.3,30.4) ~T Left/Top max=36x14.4
Line (275.3,37.6) (291.3,37.6) stroke=#FF008000 ~SY
PopClip
Rectangle [L355.6 T68 W86.4 H131.2] ~LB
PushClip [L355.6 T68 W86.4 H131.2]
Text 'Alpha' at (383.6,76) ~T Left/Top max=50.4x14.4
Line (363.6,83.2) (379.6,83.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (383.6,90.4) ~T Left/Top max=50.4x14.4
Line (363.6,97.6) (379.6,97.6) stroke=#FFC88D00 ~SY
Text 'Gamma' at (383.6,104.8) ~T Left/Top max=50.4x14.4
Line (363.6,112) (379.6,112) stroke=#FFCC0000 ~SY
Text 'Delta' at (383.6,119.2) ~T Left/Top max=50.4x14.4
Line (363.6,126.4) (379.6,126.4) stroke=#FF204A87 ~SY
Text 'Epsilon' at (383.6,133.6) ~T Left/Top max=50.4x14.4
Line (363.6,140.8) (379.6,140.8) stroke=#FFFF0000 ~SY
Text 'Zeta' at (383.6,148) ~T Left/Top max=50.4x14.4
Line (363.6,155.2) (379.6,155.2) stroke=#FFFFA500 ~SY
Text 'Eta' at (383.6,162.4) ~T Left/Top max=50.4x14.4
Line (363.6,169.6) (379.6,169.6) stroke=#FFFFFF00 ~SY
Text 'Theta' at (383.6,176.8) ~T Left/Top max=50.4x14.4
Line (363.6,184) (379.6,184) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"avail right and top outside"#,
        width: 450.0,
        height: 300.0,
        plot_area: [33.4, 68.0, 307.0, 198.60000000000002],
        plot_and_axis_area: [8.0, 60.8, 339.59999999999997, 231.20000000000002],
        legend_areas: &[[355.59999999999997, 68.0, 86.4, 131.20000000000002], [34.49999999999997, 8.0, 304.8, 44.8]],
        calls: r#"PushClip [L0 T0 W450 H300]
PushClip [L33.4 T68 W307 H198.6]
Line (36.4098,264.6529) (186.9,252.4838) (337.3902,240.3147) stroke=#FF4E9A06 ~SE
Line (36.4098,264.6529) (186.9,240.3147) (337.3902,215.9765) stroke=#FFC88D00 ~SE
Line (36.4098,264.6529) (186.9,228.1456) (337.3902,191.6382) stroke=#FFCC0000 ~SE
Line (36.4098,264.6529) (186.9,215.9765) (337.3902,167.3) stroke=#FF204A87 ~SE
Line (36.4098,264.6529) (186.9,203.8074) (337.3902,142.9618) stroke=#FFFF0000 ~SE
Line (36.4098,264.6529) (186.9,191.6382) (337.3902,118.6235) stroke=#FFFFA500 ~SE
Line (36.4098,264.6529) (186.9,179.4691) (337.3902,94.2853) stroke=#FFFFFF00 ~SE
Line (36.4098,264.6529) (186.9,167.3) (337.3902,69.9471) stroke=#FF008000 ~SE
PopClip
Rectangle [L33.4 T68 W307 H198.6] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L355.6 T68 W86.4 H131.2] ~LB
PushClip [L355.6 T68 W86.4 H131.2]
Text 'Alpha' at (383.6,76) ~T Left/Top max=50.4x14.4
Line (363.6,83.2) (379.6,83.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (383.6,90.4) ~T Left/Top max=50.4x14.4
Line (363.6,97.6) (379.6,97.6) stroke=#FFC88D00 ~SY
Text 'Gamma' at (383.6,104.8) ~T Left/Top max=50.4x14.4
Line (363.6,112) (379.6,112) stroke=#FFCC0000 ~SY
Text 'Delta' at (383.6,119.2) ~T Left/Top max=50.4x14.4
Line (363.6,126.4) (379.6,126.4) stroke=#FF204A87 ~SY
Text 'Epsilon' at (383.6,133.6) ~T Left/Top max=50.4x14.4
Line (363.6,140.8) (379.6,140.8) stroke=#FFFF0000 ~SY
Text 'Zeta' at (383.6,148) ~T Left/Top max=50.4x14.4
Line (363.6,155.2) (379.6,155.2) stroke=#FFFFA500 ~SY
Text 'Eta' at (383.6,162.4) ~T Left/Top max=50.4x14.4
Line (363.6,169.6) (379.6,169.6) stroke=#FFFFFF00 ~SY
Text 'Theta' at (383.6,176.8) ~T Left/Top max=50.4x14.4
Line (363.6,184) (379.6,184) stroke=#FF008000 ~SY
PopClip
Rectangle [L34.5 T8 W304.8 H44.8] ~LB
PushClip [L34.5 T8 W304.8 H44.8]
Text 'Alpha' at (62.5,16) ~T Left/Top max=268.8x14.4
Line (42.5,23.2) (58.5,23.2) stroke=#FF4E9A06 ~SY
Text 'Beta' at (142.5,16) ~T Left/Top max=188.8x14.4
Line (122.5,23.2) (138.5,23.2) stroke=#FFC88D00 ~SY
Text 'Gamma' at (215.3,16) ~T Left/Top max=116x14.4
Line (195.3,23.2) (211.3,23.2) stroke=#FFCC0000 ~SY
Text 'Delta' at (295.3,16) ~T Left/Top max=36x14.4
Line (275.3,23.2) (291.3,23.2) stroke=#FF204A87 ~SY
Text 'Epsilon' at (62.5,30.4) ~T Left/Top max=268.8x14.4
Line (42.5,37.6) (58.5,37.6) stroke=#FFFF0000 ~SY
Text 'Zeta' at (156.9,30.4) ~T Left/Top max=174.4x14.4
Line (136.9,37.6) (152.9,37.6) stroke=#FFFFA500 ~SY
Text 'Eta' at (229.7,30.4) ~T Left/Top max=101.6x14.4
Line (209.7,37.6) (225.7,37.6) stroke=#FFFFFF00 ~SY
Text 'Theta' at (295.3,30.4) ~T Left/Top max=36x14.4
Line (275.3,37.6) (291.3,37.6) stroke=#FF008000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"orientation after render"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[41.4, 168.5, 72.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFC88D00 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L41.4 T168.5 W72 H44.8] ~LB
PushClip [L41.4 T168.5 W72 H44.8]
Text 'Alpha' at (69.4,176.5) ~T Left/Top max=36x14.4
Line (49.4,183.7) (65.4,183.7) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,190.9) ~T Left/Top max=36x14.4
Line (49.4,198.1) (65.4,198.1) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"render twice 1"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 15.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,305.7366) (500.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,248.3183) (500.1784,133.4817) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T15.2 W72 H59.2] ~LB
PushClip [L520 T15.2 W72 H59.2]
Text 'Alpha' at (548,23.2) ~T Left/Top max=36x14.4
Line (528,30.4) (544,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,37.6) ~T Left/Top max=36x14.4
Line (528,44.8) (544,44.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,52) ~T Left/Top max=36x14.4
Line (528,59.2) (544,59.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"render twice 2"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 471.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 503.99999999999994, 384.0],
        legend_areas: &[[520.0, 15.2, 72.0, 59.199999999999996]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W471.4 H351.4]
Line (38.0216,363.1549) (269.1,305.7366) (500.1784,248.3183) stroke=#FF4E9A06 ~SE
Line (38.0216,363.1549) (269.1,248.3183) (500.1784,133.4817) stroke=#FFC88D00 ~SE
Line (38.0216,363.1549) (269.1,190.9) (500.1784,18.6451) stroke=#FFCC0000 ~SE
PopClip
Rectangle [L33.4 T15.2 W471.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T15.2 W72 H59.2] ~LB
PushClip [L520 T15.2 W72 H59.2]
Text 'Alpha' at (548,23.2) ~T Left/Top max=36x14.4
Line (528,30.4) (544,30.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,37.6) ~T Left/Top max=36x14.4
Line (528,44.8) (544,44.8) stroke=#FFC88D00 ~SY
Text 'Gamma' at (548,52) ~T Left/Top max=36x14.4
Line (528,59.2) (544,59.2) stroke=#FFCC0000 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"ORDER all layers"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 42.8, 471.4, 323.8],
        plot_and_axis_area: [8.0, 35.599999999999994, 503.99999999999994, 356.4],
        legend_areas: &[[520.0, 42.8, 72.0, 44.8], [41.4, 50.8, 72.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
Rectangle [L33.4 T42.8 W471.4 H323.8] fill=#FFD3D3D3 stroke=#00000000 t=0 Automatic
PushClip [L33.4 T42.8 W471.4 H323.8]
Rectangle [L232.7 T265.6627 W72.8 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'belowaxes' at (269.1,284.0627) ~T Center/Bottom max=none
PopClip
PushClip [L33.4 T42.8 W471.4 H323.8]
Rectangle [L225.5 T265.6627 W87.2 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'belowseries' at (269.1,284.0627) ~T Center/Bottom max=none
PopClip
PushClip [L33.4 T42.8 W471.4 H323.8]
Line (38.0216,363.4255) (269.1,284.0627) (500.1784,204.7) stroke=#FF4E9A06 ~SE
Line (38.0216,363.4255) (269.1,204.7) (500.1784,45.9745) stroke=#FFC88D00 ~SE
PopClip
PushClip [L33.4 T42.8 W471.4 H323.8]
Rectangle [L243.5 T265.6627 W51.2 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'above1' at (269.1,284.0627) ~T Center/Bottom max=none
Line (33.4,315.8078) (504.8,315.8078) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L449.6 T315.8078 W43.2 H14.4] ~TB
Text 'above2' at (492.8,315.8078) ~T Right/Top max=none
PopClip
Text 'Order' at (269.1,8) fill=#FF000000 font=Segoe UI size=18 weight=700 rot=0 Center/Top max=424.26xMAX
Rectangle [L33.4 T42.8 W471.4 H323.8] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L520 T42.8 W72 H44.8] ~LB
PushClip [L520 T42.8 W72 H44.8]
Text 'Alpha' at (548,50.8) ~T Left/Top max=36x14.4
Line (528,58) (544,58) stroke=#FF4E9A06 ~SY
Text 'Beta' at (548,65.2) ~T Left/Top max=36x14.4
Line (528,72.4) (544,72.4) stroke=#FFC88D00 ~SY
PopClip
Rectangle [L41.4 T50.8 W72 H44.8] ~LB
PushClip [L41.4 T50.8 W72 H44.8]
Text 'Alpha' at (69.4,58.8) ~T Left/Top max=36x14.4
Line (49.4,66) (65.4,66) stroke=#FF4E9A06 ~SY
Text 'Beta' at (69.4,73.2) ~T Left/Top max=36x14.4
Line (49.4,80.4) (65.4,80.4) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"ORDER tool tips"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 42.8, 551.4, 323.8],
        plot_and_axis_area: [8.0, 35.599999999999994, 584.0, 356.4],
        legend_areas: &[[504.79999999999995, 50.8, 72.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
ToolTip ''
ToolTip ''
ToolTip ''
ToolTip ''
ToolTip ''
ToolTip ''
ToolTip ''
PushClip [L33.4 T42.8 W551.4 H323.8]
ToolTip 's0'
Line (38.8059,363.4255) (309.1,284.0627) (579.3941,204.7) stroke=#FF4E9A06 ~SE
ToolTip ''
Line (38.8059,363.4255) (309.1,204.7) (579.3941,45.9745) stroke=#FFC88D00 ~SE
PopClip
ToolTip ''
PushClip [L33.4 T42.8 W551.4 H323.8]
ToolTip 'a0'
Rectangle [L301.5 T265.6627 W15.2 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'a' at (309.1,284.0627) ~T Center/Bottom max=none
PopClip
ToolTip ''
ToolTip 'tt'
Text 'Tips' at (309.1,8) fill=#FF000000 font=Segoe UI size=18 weight=700 rot=0 Center/Top max=496.26xMAX
ToolTip ''
Rectangle [L33.4 T42.8 W551.4 H323.8] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
ToolTip ''
ToolTip 'l0'
Rectangle [L504.8 T50.8 W72 H44.8] ~LB
PushClip [L504.8 T50.8 W72 H44.8]
ToolTip 's0'
Text 'Alpha' at (532.8,58.8) ~T Left/Top max=36x14.4
Line (512.8,66) (528.8,66) stroke=#FF4E9A06 ~SY
ToolTip ''
ToolTip ''
Text 'Beta' at (532.8,73.2) ~T Left/Top max=36x14.4
Line (512.8,80.4) (528.8,80.4) stroke=#FFC88D00 ~SY
ToolTip ''
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"CLIPS stacked"#,
        width: 600.0,
        height: 400.0,
        plot_area: [40.599999999999994, 15.2, 544.1999999999999, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L40.6 T15.2 W544.2 H175.7]
Line (45.9353,189.1775) (579.4647,16.9225) stroke=#FF4E9A06 ~SE
PopClip
PushClip [L40.6 T208.47 W544.2 H158.13]
Line (45.9353,210.0203) (579.4647,365.0497) stroke=#FFC88D00 ~SE
PopClip
PushClip [L40.6 T15.2 W544.2 H175.7]
Line (45.9353,103.05) (579.4647,171.952) stroke=#FFCC0000 ~SE
PopClip
PushClip [L40.6 T15.2 W544.2 H175.7]
Rectangle [L301.5 T84.65 W22.4 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'ta' at (312.7,103.05) ~T Center/Bottom max=none
PopClip
PushClip [L40.6 T208.47 W544.2 H158.13]
Rectangle [L301.5 T269.135 W22.4 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'tb' at (312.7,287.535) ~T Center/Bottom max=none
Line (40.6,326.2924) (584.8,326.2924) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L558.4 T326.2924 W14.4 H14.4] ~TB
Text 'lb' at (572.8,326.2924) ~T Right/Top max=none
PopClip
PushClip [L40.6 T15.2 W544.2 H351.4]
Line (40.6,326.2924) (584.8,326.2924) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L544 T326.2924 W28.8 H14.4] ~TB
Text 'lbnc' at (572.8,326.2924) ~T Right/Top max=none
Rectangle [L294.3 T269.135 W36.8 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'tbnc' at (312.7,287.535) ~T Center/Bottom max=none
PopClip
Rectangle [L40.6 T15.2 W544.2 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"CLIPS invisible series"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FF4E9A06 ~SE
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"CLIPS no series"#,
        width: 600.0,
        height: 400.0,
        plot_area: [40.599999999999994, 15.2, 540.6, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L40.6 T15.2 W540.6 H351.4]
Rectangle [L49.23 T330.63 W36.8 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'only' at (67.63,349.03) ~T Center/Bottom max=none
PopClip
Rectangle [L40.6 T15.2 W540.6 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"SELECT everything selected"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FFFF00FF ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFC88D00 ~SE
PopClip
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L139.3235 T310.3039 W15.2 H22.4] fill=#FFFFFFE0 stroke=#FF000000 t=1 Automatic
Text 'T' at (146.9235,328.7039) fill=#FFFF00FF font=Segoe UI size=12 weight=400 rot=0 Center/Bottom max=none
Line (33.4,277.0275) (584.8,277.0275) stroke=#FFFF00FF t=1 Automatic dash[4,1] Miter
Rectangle [L565.6 T277.0275 W7.2 H14.4] ~TB
Text 'h' at (572.8,277.0275) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H44.8] ~LB
PushClip [L504.8 T23.2 W72 H44.8]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FFFF00FF ~SY
Text 'Beta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"SELECT items"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[[504.79999999999995, 23.2, 72.0, 44.8]],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (38.8059,363.1549) (309.1,277.0275) (579.3941,190.9) stroke=#FF4E9A06 ~SE
Line (38.8059,363.1549) (309.1,190.9) (579.3941,18.6451) stroke=#FFC88D00 ~SE
PopClip
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L139.3235 T310.3039 W15.2 H22.4] fill=#FFFFFFE0 stroke=#FF000000 t=1 Automatic
Text 'T' at (146.9235,328.7039) fill=#FFFF00FF font=Segoe UI size=12 weight=400 rot=0 Center/Bottom max=none
Line (33.4,277.0275) (584.8,277.0275) stroke=#FFFF00FF t=1 Automatic dash[4,1] Miter
Rectangle [L565.6 T277.0275 W7.2 H14.4] ~TB
Text 'h' at (572.8,277.0275) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
Rectangle [L504.8 T23.2 W72 H44.8] ~LB
PushClip [L504.8 T23.2 W72 H44.8]
Text 'Alpha' at (532.8,31.2) ~T Left/Top max=36x14.4
Line (512.8,38.4) (528.8,38.4) stroke=#FF4E9A06 ~SY
Text 'Beta' at (532.8,45.6) ~T Left/Top max=36x14.4
Line (512.8,52.8) (528.8,52.8) stroke=#FFC88D00 ~SY
PopClip
PopClip
CleanUp"#,
    },
];
