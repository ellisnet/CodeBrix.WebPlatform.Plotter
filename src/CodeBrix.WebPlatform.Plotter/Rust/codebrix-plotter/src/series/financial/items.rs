//! The items of the financial series (C# `HighLowItem`, `OhlcvItem`).

use crate::PlotterError;

/// One bar of a high/low or candlestick series (C# `HighLowItem`): an x (usually a time) and
/// the high, low, open and close prices. Open and close may be NaN (a high/low bar without
/// ticks).
///
/// ```
/// use codebrix_plotter::series::HighLowItem;
/// let bar = HighLowItem::new(0.0, 10.0, 5.0, 6.0, 9.0);
/// assert_eq!((bar.high, bar.low, bar.open, bar.close), (10.0, 5.0, 6.0, 9.0));
/// assert!(HighLowItem::high_low(1.0, 5.0, 2.0).open.is_nan());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HighLowItem {
    /// The x value (C# `X`).
    pub x: f64,
    /// The highest price (C# `High`).
    pub high: f64,
    /// The lowest price (C# `Low`).
    pub low: f64,
    /// The opening price; NaN for none (C# `Open`).
    pub open: f64,
    /// The closing price; NaN for none (C# `Close`).
    pub close: f64,
}

impl HighLowItem {
    /// The undefined item, every value NaN (C# `HighLowItem.Undefined`).
    pub const UNDEFINED: HighLowItem = HighLowItem { x: f64::NAN, high: f64::NAN, low: f64::NAN, open: f64::NAN, close: f64::NAN };

    /// An item (C# `new HighLowItem(x, high, low, open, close)` - note the order: high before
    /// low, then open and close).
    pub const fn new(x: f64, high: f64, low: f64, open: f64, close: f64) -> HighLowItem {
        HighLowItem { x, high, low, open, close }
    }

    /// An item without open and close (C# `new HighLowItem(x, high, low)`: both NaN).
    pub const fn high_low(x: f64, high: f64, low: f64) -> HighLowItem {
        HighLowItem { x, high, low, open: f64::NAN, close: f64::NAN }
    }
}

/// One bar of a volume series (C# `OhlcvItem`): an x, the four prices and the buy and sell
/// volumes.
///
/// ```
/// use codebrix_plotter::series::OhlcvItem;
/// let bar = OhlcvItem::new(0.0, 6.0, 10.0, 5.0, 9.0, 100.0, 40.0);
/// assert!(bar.is_valid());
/// assert!(!OhlcvItem::UNDEFINED.is_valid());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OhlcvItem {
    /// The x value (C# `X`).
    pub x: f64,
    /// The opening price (C# `Open`).
    pub open: f64,
    /// The highest price (C# `High`).
    pub high: f64,
    /// The lowest price (C# `Low`).
    pub low: f64,
    /// The closing price (C# `Close`).
    pub close: f64,
    /// The volume bought (C# `BuyVolume`, 0).
    pub buy_volume: f64,
    /// The volume sold (C# `SellVolume`, 0).
    pub sell_volume: f64,
}

impl OhlcvItem {
    /// The undefined item: NaN x and prices, no volume (C# `OhlcvItem.Undefined`).
    pub const UNDEFINED: OhlcvItem = OhlcvItem { x: f64::NAN, open: f64::NAN, high: f64::NAN, low: f64::NAN, close: f64::NAN, buy_volume: 0.0, sell_volume: 0.0 };

    /// An item (C# `new OhlcvItem(x, open, high, low, close, buyvolume, sellvolume)` - note the
    /// order: open, high, low, close).
    pub const fn new(x: f64, open: f64, high: f64, low: f64, close: f64, buy_volume: f64, sell_volume: f64) -> OhlcvItem {
        OhlcvItem { x, open, high, low, close, buy_volume, sell_volume }
    }

    /// True when the x and the four prices are numbers (C# `IsValid()`, observed: the volumes are
    /// not checked).
    pub fn is_valid(&self) -> bool {
        !(self.x.is_nan() || self.open.is_nan() || self.high.is_nan() || self.low.is_nan() || self.close.is_nan())
    }

    /// The index of the last item whose x is at most `target_x` in items sorted by x, 0 when
    /// none is (C# static `OhlcvItem.FindIndex(items, targetX, guessIdx)`). `guess` only speeds
    /// the search up. DIFFERENCE: .NET answers 0 for every target when the guess is -1; here
    /// there is no such guess and the answer never depends on it.
    pub fn find_index(items: &[OhlcvItem], target_x: f64, guess: usize) -> usize {
        crate::series::find_window_start_index(items, |i| i.x, target_x, guess)
    }
}

/// The error of appending a bar out of order (C# `VolumeSeries.Append` throws
/// `ArgumentException`).
pub(super) fn out_of_order_error(x: f64, last: f64) -> PlotterError {
    PlotterError::new(format!("a bar at x = {x} cannot be appended after the bar at x = {last}: bars must be appended in order of x"))
}
