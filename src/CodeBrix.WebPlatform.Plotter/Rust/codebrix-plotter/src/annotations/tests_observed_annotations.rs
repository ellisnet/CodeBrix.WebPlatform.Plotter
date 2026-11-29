//! Generated from the .NET library's draw records
//! (`out_annot.txt, out_annot2.txt`): one line per draw call as the observation
//! program printed it (measurements, tool tips and axis ticks / labels left out; a title's clip height written MAX;
//! the abbreviations of `tests_support::ABBREVIATIONS`), one call per line,
//! and the observed areas. Do not edit by hand.

use crate::legends::tests_support::ObservedCase;

pub(super) const OBSERVED_ANNOTATIONS: &[ObservedCase] = &[
    ObservedCase {
        label: r#"text default"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L287.1 T172.5 W44 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'Hello' at (309.1,190.9) ~T Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text align Left Top"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L305.1 T186.9 W22.4 H22.4] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Hg' at (309.1,190.9) ~T Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text align Left Middle"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L305.1 T179.7 W22.4 H22.4] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Hg' at (309.1,190.9) ~T Left/Middle max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text align Left Bottom"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L305.1 T172.5 W22.4 H22.4] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Hg' at (309.1,190.9) ~T Left/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text align Center Top"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L297.9 T186.9 W22.4 H22.4] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Hg' at (309.1,190.9) ~T Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text align Center Middle"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L297.9 T179.7 W22.4 H22.4] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Hg' at (309.1,190.9) ~T Center/Middle max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text align Center Bottom"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L297.9 T172.5 W22.4 H22.4] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Hg' at (309.1,190.9) ~T Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text align Right Top"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L290.7 T186.9 W22.4 H22.4] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Hg' at (309.1,190.9) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text align Right Middle"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L290.7 T179.7 W22.4 H22.4] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Hg' at (309.1,190.9) ~T Right/Middle max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text align Right Bottom"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L290.7 T172.5 W22.4 H22.4] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Hg' at (309.1,190.9) ~T Right/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text rotation 30"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Polygon (314.8359,172.9651) (340.4703,187.7651) (329.2703,207.1641) (303.6359,192.3641) fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic solid Miter
Text 'Rot' at (309.1,190.9) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=30 Left/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text rotation -90"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L290.7 T165.3 W22.4 H29.6] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Rot' at (309.1,190.9) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Left/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text rotation 90"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L305.1 T186.9 W22.4 H29.6] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Rot' at (309.1,190.9) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=90 Left/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text rotation 180"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L283.5 T186.9 W29.6 H22.4] fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic
Text 'Rot' at (309.1,190.9) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=180 Left/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text offset"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L325.1 T152.5 W29.6 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'Off' at (329.1,170.9) ~T Left/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text offset rotated"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Polygon (331.6456,147.4241) (352.5759,168.3544) (336.7368,184.1936) (315.8064,163.2632) fill=#FFFFFF00 stroke=#FF000000 t=1 Automatic solid Miter
Text 'Off' at (329.1,170.9) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=45 Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text boxed"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L283.1 T172.5 W50 H20.4] fill=#FFFFFFE0 stroke=#FF000000 t=2 Automatic
Text 'Boxed' at (309.1,190.9) ~T Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text no stroke"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L297.9 T172.5 W22.4 H22.4] fill=#FFFFFFE0 stroke=#FF000000 t=0 Automatic
Text 'NS' at (309.1,190.9) ~T Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text font"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L173.22 T270.72 W51.2 H29.6] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'Bold' at (198.82,296.32) fill=#FFFF0000 font=F size=18 weight=700 rot=0 Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text two lines"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L452.52 T52.68 W44 H36.8] fill=#FFE6E6FA stroke=#FF000000 t=1 Automatic
Text 'Two\nlines' at (474.52,85.48) ~T Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text two lines aligned"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Polygon (438.3004,68.0404) (479.6469,83.0893) (467.0605,117.67) (425.714,102.6211) fill=#00000000 stroke=#FF000000 t=1 Automatic solid Miter
Text 'Two\nlines' at (474.52,85.48) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=20 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text outside range"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L680.28 T172.5 W29.6 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'Out' at (695.08,190.9) ~T Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text noclip"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L680.28 T172.5 W29.6 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'Out' at (695.08,190.9) ~T Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text layers"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L272.7 T172.5 W72.8 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'BelowAxes' at (309.1,190.9) ~T Center/Bottom max=none
PopClip
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L265.5 T172.5 W87.2 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'BelowSeries' at (309.1,190.9) ~T Center/Bottom max=none
PopClip
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L265.5 T172.5 W87.2 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'AboveSeries' at (309.1,190.9) ~T Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"transposed text and lines"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L437.95 T282.32 W15.2 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'T' at (441.95,286.32) ~T Left/Top max=none
Line (364.24,366.6) (364.24,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L364.24 T27.2 W14.4 H7.2] ~TB
Text 'h' at (364.24,27.2) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Top max=none
Line (88.54,366.6) (364.24,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (347.9441,35.9703) (356.8328,24.641) (368.162,33.5297) (359.2734,44.8589) ~TB solid Miter
Text 'eq' at (356.8328,24.641) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-51.8831 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line default"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,366.6) (584.8,366.6) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h text"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,261.18) (584.8,261.18) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L536.8 T261.18 W36 H14.4] ~TB
Text 'y = 3' at (572.8,261.18) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v text"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (253.96,366.6) (253.96,15.2) stroke=#FFFF0000 ~SY
Rectangle [L253.96 T27.2 W14.4 H36] ~TB
Text 'x = 4' at (253.96,27.2) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq text"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (559.6461,163.7751) (573.3664,159.4032) (577.7383,173.1235) (564.018,177.4954) ~TB solid Miter
Text 'eq' at (573.3664,159.4032) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq steep"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,1069.4) (584.8,-2444.6) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (577.3591,-2397.1802) (582.9398,-2432.7451) (597.1657,-2430.5128) (591.585,-2394.948) ~TB solid Miter
Text 'steep' at (582.9398,-2432.7451) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-81.0821 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq negative"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,50.34) (584.8,401.74) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (556.4648,383.6824) (574.6803,395.2908) (566.9413,407.4345) (548.7258,395.826) ~TB solid Miter
Text 'neg' at (574.6803,395.2908) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=32.5088 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h limited"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (143.68,120.62) (474.52,120.62) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L463.72 T120.62 W21.6 H14.4] ~TB
Text 'lim' at (474.52,120.62) ~T Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v limited"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,331.46) (309.1,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L309.1 T167.76 W14.4 H14.4] ~TB
Text 'vl' at (309.1,167.76) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq limited"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (143.68,296.32) (474.52,85.48) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (452.2567,99.6681) (464.4003,91.9292) (472.1393,104.0728) (459.9956,111.8118) ~TB solid Miter
Text 'el' at (464.4003,91.9292) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-32.5088 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h outside"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,-55.08) (584.8,-55.08) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L551.2 T-55.08 W21.6 H14.4] ~TB
Text 'out' at (572.8,-55.08) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h invisible colour"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#00000000 t=1 Automatic dash[4,1] Miter
Rectangle [L515.2 T190.9 W57.6 H14.4] ~TB
Text 'nocolour' at (572.8,190.9) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h noclip"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L558.4 T190.9 W14.4 H14.4] ~TB
Text 'nc' at (572.8,190.9) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Horizontal pos 0 Left"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L44.8336 T327.8168 W14.4 H14.4] ~TB
Text 'Tx' at (44.8336,327.8168) ~T Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Horizontal pos 0 Center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L26.2 T331.46 W14.4 H14.4] ~TB
Text 'Tx' at (33.4,331.46) ~T Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Horizontal pos 0 Right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L30.4336 T327.8168 W14.4 H14.4] ~TB
Text 'Tx' at (44.8336,327.8168) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Horizontal pos 0.3 Left"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L210.2536 T275.1068 W14.4 H14.4] ~TB
Text 'Tx' at (210.2536,275.1068) ~T Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Horizontal pos 0.3 Center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L191.62 T278.75 W14.4 H14.4] ~TB
Text 'Tx' at (198.82,278.75) ~T Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Horizontal pos 0.3 Right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L195.8536 T275.1068 W14.4 H14.4] ~TB
Text 'Tx' at (210.2536,275.1068) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Horizontal pos 1 Left"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L573.3664 T159.4032 W14.4 H14.4] ~TB
Text 'Tx' at (573.3664,159.4032) ~T Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Horizontal pos 1 Center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L577.6 T155.76 W14.4 H14.4] ~TB
Text 'Tx' at (584.8,155.76) ~T Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Horizontal pos 1 Right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L558.9664 T159.4032 W14.4 H14.4] ~TB
Text 'Tx' at (573.3664,159.4032) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Vertical pos 0 Left"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L44.8336 T313.4168 W14.4 H14.4] ~TB
Text 'Tx' at (44.8336,327.8168) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Vertical pos 0 Center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L33.4 T324.26 W14.4 H14.4] ~TB
Text 'Tx' at (33.4,331.46) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Vertical pos 0 Right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L44.8336 T327.8168 W14.4 H14.4] ~TB
Text 'Tx' at (44.8336,327.8168) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Vertical pos 0.3 Left"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L210.2536 T260.7068 W14.4 H14.4] ~TB
Text 'Tx' at (210.2536,275.1068) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Vertical pos 0.3 Center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L198.82 T271.55 W14.4 H14.4] ~TB
Text 'Tx' at (198.82,278.75) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Vertical pos 0.3 Right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L210.2536 T275.1068 W14.4 H14.4] ~TB
Text 'Tx' at (210.2536,275.1068) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Vertical pos 1 Left"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L573.3664 T145.0032 W14.4 H14.4] ~TB
Text 'Tx' at (573.3664,159.4032) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Vertical pos 1 Center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L584.8 T148.56 W14.4 H14.4] ~TB
Text 'Tx' at (584.8,155.76) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq Vertical pos 1 Right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L573.3664 T159.4032 W14.4 H14.4] ~TB
Text 'Tx' at (573.3664,159.4032) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq AlongLine pos 0 Left"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (44.8336,327.8168) (58.5539,323.4449) (62.9258,337.1652) (49.2055,341.5371) ~TB solid Miter
Text 'Tx' at (44.8336,327.8168) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq AlongLine pos 0 Center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (26.5398,333.6459) (40.2602,329.2741) (44.632,342.9944) (30.9117,347.3662) ~TB solid Miter
Text 'Tx' at (33.4,331.46) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq AlongLine pos 0 Right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (31.1133,332.1886) (44.8336,327.8168) (49.2055,341.5371) (35.4852,345.9089) ~TB solid Miter
Text 'Tx' at (44.8336,327.8168) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq AlongLine pos 0.3 Left"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (210.2536,275.1068) (223.9739,270.7349) (228.3458,284.4552) (214.6255,288.8271) ~TB solid Miter
Text 'Tx' at (210.2536,275.1068) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq AlongLine pos 0.3 Center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (191.9598,280.9359) (205.6802,276.5641) (210.052,290.2844) (196.3317,294.6562) ~TB solid Miter
Text 'Tx' at (198.82,278.75) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq AlongLine pos 0.3 Right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (196.5333,279.4786) (210.2536,275.1068) (214.6255,288.8271) (200.9052,293.1989) ~TB solid Miter
Text 'Tx' at (210.2536,275.1068) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq AlongLine pos 1 Left"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (573.3664,159.4032) (587.0867,155.0314) (591.4586,168.7517) (577.7383,173.1235) ~TB solid Miter
Text 'Tx' at (573.3664,159.4032) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq AlongLine pos 1 Center"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (577.9398,157.9459) (591.6602,153.5741) (596.032,167.2944) (582.3117,171.6662) ~TB solid Miter
Text 'Tx' at (584.8,155.76) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq AlongLine pos 1 Right"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (559.6461,163.7751) (573.3664,159.4032) (577.7383,173.1235) (564.018,177.4954) ~TB solid Miter
Text 'Tx' at (573.3664,159.4032) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h Horizontal Top"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L558.4 T190.9 W14.4 H14.4] ~TB
Text 'Tx' at (572.8,190.9) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v Horizontal Top"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,366.6) (309.1,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L294.7 T27.2 W14.4 H14.4] ~TB
Text 'Tx' at (309.1,27.2) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h Horizontal Middle"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L558.4 T183.7 W14.4 H14.4] ~TB
Text 'Tx' at (572.8,190.9) ~T Right/Middle max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v Horizontal Middle"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,366.6) (309.1,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L294.7 T20 W14.4 H14.4] ~TB
Text 'Tx' at (309.1,27.2) ~T Right/Middle max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h Horizontal Bottom"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L558.4 T176.5 W14.4 H14.4] ~TB
Text 'Tx' at (572.8,190.9) ~T Right/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v Horizontal Bottom"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,366.6) (309.1,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L294.7 T12.8 W14.4 H14.4] ~TB
Text 'Tx' at (309.1,27.2) ~T Right/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h Vertical Top"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L572.8 T190.9 W14.4 H14.4] ~TB
Text 'Tx' at (572.8,190.9) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v Vertical Top"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,366.6) (309.1,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L309.1 T27.2 W14.4 H14.4] ~TB
Text 'Tx' at (309.1,27.2) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h Vertical Middle"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L565.6 T190.9 W14.4 H14.4] ~TB
Text 'Tx' at (572.8,190.9) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Middle max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v Vertical Middle"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,366.6) (309.1,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L301.9 T27.2 W14.4 H14.4] ~TB
Text 'Tx' at (309.1,27.2) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Middle max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h Vertical Bottom"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L558.4 T190.9 W14.4 H14.4] ~TB
Text 'Tx' at (572.8,190.9) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v Vertical Bottom"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,366.6) (309.1,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L294.7 T27.2 W14.4 H14.4] ~TB
Text 'Tx' at (309.1,27.2) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h AlongLine Top"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L558.4 T190.9 W14.4 H14.4] ~TB
Text 'Tx' at (572.8,190.9) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v AlongLine Top"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,366.6) (309.1,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L309.1 T27.2 W14.4 H14.4] ~TB
Text 'Tx' at (309.1,27.2) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h AlongLine Middle"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L558.4 T183.7 W14.4 H14.4] ~TB
Text 'Tx' at (572.8,190.9) ~T Right/Middle max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v AlongLine Middle"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,366.6) (309.1,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L301.9 T27.2 W14.4 H14.4] ~TB
Text 'Tx' at (309.1,27.2) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Middle max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line h AlongLine Bottom"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L558.4 T176.5 W14.4 H14.4] ~TB
Text 'Tx' at (572.8,190.9) ~T Right/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line v AlongLine Bottom"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,366.6) (309.1,15.2) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L294.7 T27.2 W14.4 H14.4] ~TB
Text 'Tx' at (309.1,27.2) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line margin padding"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (537.7317,170.758) (551.452,166.3861) (555.8239,180.1064) (542.1036,184.4783) ~TB solid Miter
Text 'mp' at (551.452,166.3861) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line border"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,296.32) (584.8,296.32) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L568.8 T294.32 W65.6 H18.4] fill=#FFFFFFFF stroke=#FFFF4500 t=1 Automatic
Text 'bordered' at (572.8,296.32) ~T Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line border along"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (511.2084,177.1104) (575.6176,156.5868) (581.5075,175.0711) (517.0983,195.5947) fill=#FFFFFFFF stroke=#FFFF4500 ~SY
Text 'bordered' at (570.508,160.314) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line text rotation"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L551.2 T190.9 W21.6 H14.4] ~TB
Text 'rot' at (572.8,190.9) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line text font"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L524.8 T190.9 W48 H24] ~TB
Text 'font' at (572.8,190.9) fill=#FF008000 font=F size=20 weight=700 rot=0 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line text two lines"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,190.9) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L536.8 T190.9 W36 H28.8] ~TB
Text 'two\nlines' at (572.8,190.9) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line dashes join thickness"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,296.32) (584.8,190.9) stroke=#FF0000FF t=3 Automatic dash[4,1,1,1] Round
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line minimum segment length"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,296.32) (584.8,190.9) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line reversed x"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (584.8,331.46) (33.4,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (552.786,321.2589) (573.3664,327.8168) (568.9945,341.5371) (548.4141,334.9792) ~TB solid Miter
Text 'rev' at (573.3664,327.8168) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=17.6741 Right/Top max=none
Line (584.8,85.48) (33.4,85.48) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L544 T85.48 W28.8 H14.4] ~TB
Text 'revh' at (572.8,85.48) ~T Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line with auto axes"#,
        width: 600.0,
        height: 400.0,
        plot_area: [47.8, 15.2, 537.0, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L47.8 T15.2 W537 H351.4]
Line (53.0647,193.5908) (105.7118,44.7956) (158.3588,32.802) (211.0059,168.6369) (263.6529,327.4142) (316.3,363.1549) (368.9471,242.9991) (421.5941,77.4175) (474.2412,18.6451) (526.8882,120.7169) (579.5353,289.7886) stroke=#FF4E9A06 ~SE
PopClip
PushClip [L47.8 T15.2 W537 H351.4]
Line (47.8,105.1771) (584.8,105.1771) stroke=#FFFF0000 t=1 Automatic dash[4,1] Miter
Rectangle [L522.4 T105.1771 W50.4 H14.4] ~TB
Text 'y = 0.5' at (572.8,105.1771) ~T Right/Top max=none
PopClip
Rectangle [L47.8 T15.2 W537 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq pos 0.02 Left (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (57.7672,323.6956) (71.4875,319.3237) (75.8594,333.044) (62.1391,337.4159) ~TB solid Miter
Text 'Tx' at (57.7672,323.6956) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq pos 0.02 Right (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (40.2357,329.2819) (53.956,324.91) (58.3279,338.6303) (44.6076,343.0022) ~TB solid Miter
Text 'Tx' at (53.956,324.91) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq pos 0.5 Left (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (299.572,246.646) (313.2923,242.2741) (317.6642,255.9944) (303.9439,260.3663) ~TB solid Miter
Text 'Tx' at (299.572,246.646) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq pos 0.5 Right (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (282.0405,252.2323) (295.7608,247.8604) (300.1327,261.5807) (286.4124,265.9526) ~TB solid Miter
Text 'Tx' at (295.7608,247.8604) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq pos 0.7 Left (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (409.852,211.506) (423.5723,207.1341) (427.9442,220.8544) (414.2239,225.2263) ~TB solid Miter
Text 'Tx' at (409.852,211.506) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq pos 0.7 Right (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (392.3205,217.0923) (406.0408,212.7204) (410.4127,226.4407) (396.6924,230.8126) ~TB solid Miter
Text 'Tx' at (406.0408,212.7204) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq pos 0.99 Left (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (569.758,160.553) (583.4783,156.1811) (587.8502,169.9014) (574.1299,174.2733) ~TB solid Miter
Text 'Tx' at (569.758,160.553) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Left/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq pos 0.99 Right (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (552.2265,166.1393) (565.9468,161.7674) (570.3187,175.4877) (556.5984,179.8596) ~TB solid Miter
Text 'Tx' at (565.9468,161.7674) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line eq center padding (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (33.4,331.46) (584.8,155.76) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Polygon (302.2398,245.7959) (315.9602,241.4241) (320.332,255.1444) (306.6117,259.5162) ~TB solid Miter
Text 'Tx' at (309.1,243.61) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-17.6741 Center/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text empty string (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L305.1 T186.9 W8 H8] fill=#00000000 stroke=#FF000000 t=1 Automatic
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line style none (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"line vertical reversed y (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Line (309.1,15.2) (309.1,366.6) stroke=#FF0000FF t=1 Automatic dash[4,1] Miter
Rectangle [L309.1 T354.6 W14.4 H14.4] ~TB
Text 'rv' at (309.1,354.6) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=-90 Right/Top max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text rotation 90 (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L305.1 T183.3 W22.4 H15.2] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'R' at (309.1,190.9) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=90 Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
    ObservedCase {
        label: r#"text rotation 180 (2)"#,
        width: 600.0,
        height: 400.0,
        plot_area: [33.4, 15.2, 551.4, 351.40000000000003],
        plot_and_axis_area: [8.0, 8.0, 584.0, 384.0],
        legend_areas: &[],
        calls: r#"PushClip [L0 T0 W600 H400]
PushClip [L33.4 T15.2 W551.4 H351.4]
Rectangle [L301.5 T186.9 W15.2 H22.4] fill=#00000000 stroke=#FF000000 t=1 Automatic
Text 'R' at (309.1,190.9) fill=#FF000000 font=Segoe UI size=12 weight=400 rot=180 Center/Bottom max=none
PopClip
Rectangle [L33.4 T15.2 W551.4 H351.4] fill=#00000000 stroke=#FF000000 t=1 PreferSharpness
PopClip
CleanUp"#,
    },
];
