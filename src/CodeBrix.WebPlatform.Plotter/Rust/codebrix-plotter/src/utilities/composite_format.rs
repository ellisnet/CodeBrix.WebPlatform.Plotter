//! The .NET COMPOSITE format strings (`"{0}\n{1}: {2:0.###}"`, `"{0,8:0.0}"`, `"{{"`), as the
//! tracker texts, label format strings and axis title format of the library use them (C#
//! `string.Format` with the invariant culture, and C# `StringHelper.Format`).

use crate::PlotterError;

/// A value that a composite format string can place: it writes itself with the format string of
/// its placeholder (`{2:0.###}` hands it `Some("0.###")`, `{2}` hands it `None`).
///
/// Numbers (`f64`, `f32`, the integer types) write through the number translator
/// ([`super::format_number`]); text (`&str`, `String`) ignores the format, as .NET does.
/// Dates and durations (`time::PrimitiveDateTime`, `OffsetDateTime`, `Date`, `Duration`) write
/// through the .NET date and time-span format translators ([`super::format_date_time`],
/// [`super::format_time_span`]), so a tracker string such as `"{2:yyyy-MM-dd}"` works with the
/// same formatter.
pub trait FormatArgument {
    /// The argument as text, for the placeholder's format string (None when it has none).
    fn format_argument(&self, format: Option<&str>) -> Result<String, PlotterError>;
}

impl FormatArgument for f64 {
    fn format_argument(&self, format: Option<&str>) -> Result<String, PlotterError> {
        super::format_number(*self, format.unwrap_or(""))
    }
}

impl FormatArgument for f32 {
    fn format_argument(&self, format: Option<&str>) -> Result<String, PlotterError> {
        super::format_number(*self as f64, format.unwrap_or(""))
    }
}

macro_rules! integer_argument {
    ($($t:ty),*) => {$(
        impl FormatArgument for $t {
            fn format_argument(&self, format: Option<&str>) -> Result<String, PlotterError> {
                match format {
                    None | Some("") => Ok(self.to_string()),
                    Some(f) => super::format_number(*self as f64, f),
                }
            }
        }
    )*};
}
integer_argument!(i32, i64, u32, u64, usize);

impl FormatArgument for str {
    fn format_argument(&self, _format: Option<&str>) -> Result<String, PlotterError> {
        Ok(self.to_string())
    }
}

impl FormatArgument for &str {
    fn format_argument(&self, _format: Option<&str>) -> Result<String, PlotterError> {
        Ok((*self).to_string())
    }
}

impl FormatArgument for String {
    fn format_argument(&self, _format: Option<&str>) -> Result<String, PlotterError> {
        Ok(self.clone())
    }
}

/// Fills a composite format string (C# `string.Format(CultureInfo.InvariantCulture, format,
/// args)`): `{index}`, `{index:format}`, `{index,alignment}`, `{index,alignment:format}`, with
/// `{{` and `}}` for literal braces. A placeholder whose index has no argument is an error that
/// says so (C# throws a FormatException).
pub fn format_composite(format: &str, args: &[&dyn FormatArgument]) -> Result<String, PlotterError> {
    let bad = |why: &str| PlotterError::new(format!("the composite format string \"{format}\" cannot be used: {why}"));
    let mut out = String::with_capacity(format.len() + 16);
    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => {
                if chars.peek() == Some(&'{') {
                    chars.next();
                    out.push('{');
                    continue;
                }
                let mut spec = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(ch) => spec.push(ch),
                        None => return Err(bad("a '{' has no closing '}' (write {{ for a brace)")),
                    }
                }
                let (head, item_format) = match spec.split_once(':') {
                    Some((h, f)) => (h, Some(f)),
                    None => (spec.as_str(), None),
                };
                let (index_text, alignment) = match head.split_once(',') {
                    Some((i, a)) => (i, Some(a)),
                    None => (head, None),
                };
                let index: usize = index_text.trim().parse().map_err(|_| bad(&format!("\"{{{spec}}}\" does not start with an argument number")))?;
                let arg = args.get(index).ok_or_else(|| bad(&format!("it names argument {index} but only {} are given", args.len())))?;
                let text = arg.format_argument(item_format)?;
                match alignment {
                    Some(a) => {
                        let width: i64 = a.trim().parse().map_err(|_| bad(&format!("\"{a}\" is not an alignment width")))?;
                        let pad = (width.unsigned_abs() as usize).saturating_sub(text.chars().count());
                        if width < 0 {
                            out.push_str(&text);
                            out.extend(std::iter::repeat_n(' ', pad));
                        } else {
                            out.extend(std::iter::repeat_n(' ', pad));
                            out.push_str(&text);
                        }
                    }
                    None => out.push_str(&text),
                }
            }
            '}' => {
                if chars.peek() == Some(&'}') {
                    chars.next();
                }
                out.push('}');
            }
            _ => out.push(c),
        }
    }
    Ok(out)
}
