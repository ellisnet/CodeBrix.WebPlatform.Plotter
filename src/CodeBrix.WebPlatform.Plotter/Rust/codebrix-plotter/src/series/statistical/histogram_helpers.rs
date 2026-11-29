//! The binning helpers (C# `HistogramHelpers`, `BinningOptions` and its three enums): bin breaks
//! and the collection of samples into [`HistogramItem`]s. Observed in the .NET library on
//! (`out_bs4bins.txt`: every option combination over several sample
//! sets and break lists, and every error case), reproduced exactly.

use super::histogram_series::HistogramItem;
use crate::PlotterError;

/// What happens to a sample outside every bin (C# `BinningOutlierMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BinningOutlierMode {
    /// An outlier is an error (C# `RejectOutliers`, the first member).
    #[default]
    RejectOutliers = 0,
    /// Outliers are dropped: they count nowhere, not even in the total (C# `IgnoreOutliers`).
    IgnoreOutliers = 1,
    /// Outliers are in no bin but count in the total the areas are fractions of (C#
    /// `CountOutliers`).
    CountOutliers = 2,
}

/// Which end of a bin belongs to it (C# `BinningIntervalType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BinningIntervalType {
    /// A bin is `[start, end)` (C# `InclusiveLowerBound`).
    #[default]
    InclusiveLowerBound = 0,
    /// A bin is `(start, end]` (C# `InclusiveUpperBound`).
    InclusiveUpperBound = 1,
}

/// Whether the outermost break that no bin includes still belongs to its bin (C#
/// `BinningExtremeValueMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BinningExtremeValueMode {
    /// A sample at the last break (lower-bound bins) or the first break (upper-bound bins) is an
    /// outlier (C# `ExcludeExtremeValues`).
    #[default]
    ExcludeExtremeValues = 0,
    /// Such a sample belongs to the last (first) bin (C# `IncludeExtremeValues`).
    IncludeExtremeValues = 1,
}

/// How samples are binned (C# `BinningOptions`; `Default` is the first member of each enum).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BinningOptions {
    /// What happens to samples outside every bin (C# `OutlierMode`).
    pub outlier_mode: BinningOutlierMode,
    /// Which end of a bin belongs to it (C# `IntervalType`).
    pub interval_type: BinningIntervalType,
    /// Whether the outermost excluded break belongs to its bin (C# `ExtremeValuesMode`).
    pub extreme_values_mode: BinningExtremeValueMode,
}

impl BinningOptions {
    /// The options (C# `new BinningOptions(outlierMode, intervalType, extremeValuesMode)`).
    pub fn new(outlier_mode: BinningOutlierMode, interval_type: BinningIntervalType, extreme_values_mode: BinningExtremeValueMode) -> BinningOptions {
        BinningOptions { outlier_mode, interval_type, extreme_values_mode }
    }
}

/// The histogram helpers (C# static class `HistogramHelpers`).
///
/// ```
/// use codebrix_plotter::series::{BinningExtremeValueMode, BinningIntervalType, BinningOptions, BinningOutlierMode, HistogramHelpers};
///
/// let breaks = HistogramHelpers::create_uniform_bins(0.0, 4.0, 4).unwrap();
/// assert_eq!(breaks, vec![0.0, 1.0, 2.0, 3.0, 4.0]);
/// let options = BinningOptions::new(BinningOutlierMode::CountOutliers, BinningIntervalType::InclusiveLowerBound, BinningExtremeValueMode::IncludeExtremeValues);
/// let items = HistogramHelpers::collect([0.5, 1.5, 1.7, 4.0, 9.0], breaks, &options).unwrap();
/// assert_eq!(items.iter().map(|it| it.count).collect::<Vec<_>>(), vec![1, 2, 0, 1]);
/// assert_eq!(items[1].area, 0.4); // 2 of 5 samples (the outlier 9 counts in the total)
/// ```
pub struct HistogramHelpers;

impl HistogramHelpers {
    /// `bin_count + 1` evenly spaced breaks from `start` to `end`: `start + i (end - start) /
    /// bin_count` (C# `CreateUniformBins`). Errors (as C#): an end or start that is not a finite
    /// number, an end not greater than the start, a bin count below 1.
    pub fn create_uniform_bins(start: f64, end: f64, bin_count: i32) -> Result<Vec<f64>, PlotterError> {
        if !start.is_finite() {
            return Err(PlotterError::new(format!("create_uniform_bins: the start ({start}) must be a finite number")));
        }
        if !end.is_finite() {
            return Err(PlotterError::new(format!("create_uniform_bins: the end ({end}) must be a finite number")));
        }
        if end <= start {
            return Err(PlotterError::new(format!("create_uniform_bins: the end ({end}) must be strictly greater than the start ({start})")));
        }
        if bin_count < 1 {
            return Err(PlotterError::new(format!("create_uniform_bins: the bin count ({bin_count}) must be positive")));
        }
        let n = bin_count as f64;
        Ok((0..=bin_count).map(|i| start + (i as f64) * (end - start) / n).collect())
    }

    /// Collects samples into bins (C# `Collect(samples, binBreaks, binningOptions)`): the breaks
    /// are sorted and made distinct, consecutive breaks bound one bin each; every sample goes into
    /// the bin that contains it (see [`BinningOptions`]); a bin's `count` is its samples, its
    /// `area` the fraction of the TOTAL (the binned samples, plus the outliers with
    /// `CountOutliers`; 0 when the total is 0), so its height is a density.
    ///
    /// Errors (as C#): fewer than two distinct breaks, a break or a sample that is not a finite
    /// number, and with `RejectOutliers` a sample in no bin (the first one, in sample order).
    pub fn collect(samples: impl IntoIterator<Item = f64>, bin_breaks: impl IntoIterator<Item = f64>, options: &BinningOptions) -> Result<Vec<HistogramItem>, PlotterError> {
        let mut breaks: Vec<f64> = bin_breaks.into_iter().collect();
        if let Some(b) = breaks.iter().find(|b| !b.is_finite()) {
            return Err(PlotterError::new(format!("collect: the bin breaks must be finite numbers, and {b} is not one")));
        }
        breaks.sort_by(f64::total_cmp);
        breaks.dedup();
        if breaks.len() < 2 {
            return Err(PlotterError::new("collect: at least 2 distinct bin breaks must be given (each pair of consecutive breaks bounds one bin)"));
        }
        let samples: Vec<f64> = samples.into_iter().collect();
        if let Some(s) = samples.iter().find(|s| !s.is_finite()) {
            return Err(PlotterError::new(format!("collect: the samples must be finite numbers, and {s} is not one")));
        }
        let bins = breaks.len() - 1;
        let mut counts = vec![0i32; bins];
        let mut total = 0usize;
        let include = options.extreme_values_mode == BinningExtremeValueMode::IncludeExtremeValues;
        for &s in &samples {
            let bin = match options.interval_type {
                BinningIntervalType::InclusiveLowerBound => {
                    // The last break <= s.
                    let k = breaks.partition_point(|&b| b <= s);
                    if k >= 1 && k <= bins {
                        Some(k - 1)
                    } else if include && s == breaks[bins] {
                        Some(bins - 1)
                    } else {
                        None
                    }
                }
                BinningIntervalType::InclusiveUpperBound => {
                    // The first break >= s.
                    let k = breaks.partition_point(|&b| b < s);
                    if k >= 1 && k <= bins {
                        Some(k - 1)
                    } else if include && s == breaks[0] {
                        Some(0)
                    } else {
                        None
                    }
                }
            };
            match bin {
                Some(b) => {
                    counts[b] += 1;
                    total += 1;
                }
                None => match options.outlier_mode {
                    BinningOutlierMode::RejectOutliers => {
                        return Err(PlotterError::new(format!(
                            "collect: the sample {s} lies in no bin and the outlier mode is RejectOutliers: widen the bin breaks, or choose BinningOutlierMode::IgnoreOutliers / CountOutliers"
                        )))
                    }
                    BinningOutlierMode::IgnoreOutliers => {}
                    BinningOutlierMode::CountOutliers => total += 1,
                },
            }
        }
        Ok((0..bins)
            .map(|b| {
                let area = if total == 0 { 0.0 } else { counts[b] as f64 / total as f64 };
                HistogramItem::new(breaks[b], breaks[b + 1], area, counts[b])
            })
            .collect())
    }
}
