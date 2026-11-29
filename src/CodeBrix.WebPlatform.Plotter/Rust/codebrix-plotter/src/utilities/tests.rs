use super::*;

#[path = "tests_observed_formats.rs"]
mod observed;

#[test]
fn every_observed_dotnet_number_format_is_reproduced() {
    let mut failures = Vec::new();
    for &(format, value, want) in observed::OBSERVED {
        let got = format_number(value, format);
        match (want, got) {
            ("<FormatException>", Err(_)) => {}
            ("<FormatException>", Ok(g)) => failures.push(format!("[{format}] {value:?}: .NET refuses it, got \"{g}\"")),
            (w, Ok(g)) if g == w => {}
            (w, Ok(g)) => failures.push(format!("[{format}] {value:?}: want \"{w}\" got \"{g}\"")),
            (w, Err(e)) => failures.push(format!("[{format}] {value:?}: want \"{w}\" got error {e}")),
        }
    }
    assert!(failures.is_empty(), "{} of {} differ:\n{}", failures.len(), observed::OBSERVED.len(), failures.join("\n"));
}

#[test]
fn untranslatable_formats_are_errors_that_say_so() {
    for f in ["C", "C2", "D", "X4", "Q", "{0}", "{0:0.0}"] {
        let e = format_number(1.5, f).unwrap_err();
        assert!(e.message().contains("cannot be translated"), "{f}: {e}");
    }
}

#[test]
fn the_axis_default_g6_and_rounding_rules() {
    assert_eq!(format_number(1.0 / 3.0, "g6").unwrap(), "0.333333");
    assert_eq!(format_number(1234567.891, "g6").unwrap(), "1.23457e+06");
    assert_eq!(format_number(1e7, "g6").unwrap(), "1e+07");
    assert_eq!(format_number(2e-7, "g6").unwrap(), "2e-07");
    assert_eq!(format_number(0.00015, "g6").unwrap(), "0.00015");
    assert_eq!(format_number(120000.0, "g6").unwrap(), "120000");
    assert_eq!(format_number(0.20000000000000007, "g6").unwrap(), "0.2");
    // Negative values keep their sign when they round to zero (observed).
    assert_eq!(format_number(-0.0001, "0.0").unwrap(), "-0.0");
    assert_eq!(format_number(-0.0001, "F1").unwrap(), "-0.0");
    assert_eq!(format_number(-0.0001, "#.#").unwrap(), "");
    assert_eq!(format_number(-0.0001, "0.00;(0.00)").unwrap(), "-0.00");
    assert_eq!(format_number(-0.04, "0.00;(0.00)").unwrap(), "(0.04)");
}

#[test]
fn composite_formats_match_dotnet() {
    let x = 1.23456f64;
    assert_eq!(format_composite("{0}\n{1}: {2:0.###}", &[&"Series", &"X", &x]).unwrap(), "Series\nX: 1.235");
    assert_eq!(format_composite("{2:0.00} and {4}", &[&"a", &"b", &3.14259, &"d", &7]).unwrap(), "3.14 and 7");
    assert_eq!(format_composite("{0:F2}", &[&2.0]).unwrap(), "2.00");
    assert_eq!(format_composite("{{literal}} {0}", &[&5]).unwrap(), "{literal} 5");
    assert_eq!(format_composite("{0,8:0.0}|", &[&3.25]).unwrap(), "     3.3|");
    assert_eq!(format_composite("{0,-8}|", &[&"ab"]).unwrap(), "ab      |");
    // The axis title format of C# (TitleFormatString "{0} [{1}]").
    assert_eq!(format_composite("{0} [{1}]", &[&"", &"m"]).unwrap(), " [m]");
    let e = format_composite("{3}", &[&1.0]).unwrap_err();
    assert!(e.message().contains("argument 3"), "{e}");
    assert!(format_composite("{0", &[&1.0]).is_err());
    assert!(format_composite("{x}", &[&1.0]).is_err());
}

#[test]
fn date_and_duration_conversions_match_the_observed_values() {
    use time::{Date, Month, PrimitiveDateTime, Time};
    let at = |y, m, d, h, min| PrimitiveDateTime::new(Date::from_calendar_date(y, m, d).unwrap(), Time::from_hms(h, min, 0).unwrap());
    assert_eq!(date_time_to_double(at(2026, Month::January, 1, 0, 0)), 46023.0);
    assert_eq!(date_time_to_double(at(1899, Month::December, 30, 0, 0)), 0.0);
    assert_eq!(date_time_to_double(at(2026, Month::March, 1, 6, 30)), 46082.270833333336);
    assert_eq!(double_to_date_time(46082.270833333336, DEFAULT_DATE_TIME_PRECISION), Some(at(2026, Month::March, 1, 6, 30)));
    assert_eq!(double_to_date_time(-1.5, DEFAULT_DATE_TIME_PRECISION), Some(at(1899, Month::December, 28, 12, 0)));
    assert_eq!(double_to_date_time(f64::NAN, DEFAULT_DATE_TIME_PRECISION), None);
    assert_eq!(time_span_to_double(time::Duration::hours(1)), 3600.0);
    assert_eq!(double_to_time_span(90.5), Some(time::Duration::milliseconds(90500)));
    assert_eq!(double_to_time_span(f64::INFINITY), None);
}
