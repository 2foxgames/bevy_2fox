use bevy::prelude::*;
use std::{num::NonZeroUsize, time::Duration};

//==================================================================================================
// TimeSmoothingConfig
//==================================================================================================

#[derive(Debug, Clone, Copy)]
pub struct TimeSmoothingConfig {
    /// Defines how to handle delta time outliers.
    pub delta_outlier_policy: DeltaOutlierPolicy,
    /// Number of samples used to calculate the average.
    pub average_count: NonZeroUsize,
    /// Number of samples ignored on each side of the sorted samples.
    pub ignore_side_count: usize,
    /// Controls how quickly the smoothed value reacts.
    pub time_constant: f64,
}

impl Default for TimeSmoothingConfig {
    fn default() -> Self {
        Self {
            delta_outlier_policy: DeltaOutlierPolicy::Ignore {
                threshold: Duration::from_millis(100),
                fallback_smoothed_delta: Duration::from_secs_f64(1.0 / 60.0),
            },
            average_count: NonZeroUsize::new(6).unwrap(),
            ignore_side_count: 2,
            time_constant: 0.1,
        }
    }
}

impl TimeSmoothingConfig {
    pub fn window_size(&self) -> NonZeroUsize {
        NonZeroUsize::new(self.average_count.get() + (self.ignore_side_count * 2)).unwrap()
    }
}

//==================================================================================================
// DeltaOutlierThreshold
//==================================================================================================

#[derive(Debug, Clone, Copy)]
pub enum DeltaOutlierPolicy {
    None,
    /// Intervals above this threshold are ignored. The smoothed delta time from the current
    /// smoothing history is returned for the current frame. If there is no smoothing history
    /// `fallback_smoothed_delta` is returned.
    Ignore {
        threshold: Duration,
        fallback_smoothed_delta: Duration,
    },
    /// Intervals above this threshold are used as the raw smoothed delta time for the current frame
    /// and are not added to the smoothing history.
    IgnoreAndUseRaw {
        threshold: Duration,
    },
}

//==================================================================================================
// TimeSmoothing
//==================================================================================================

#[derive(Resource, Debug, Clone)]
pub struct TimeSmoothing {
    config: TimeSmoothingConfig,
    samples: Vec<Duration>,
    sorted_samples: Vec<Duration>,
    raw: Duration,
    filtered_smoothed: Duration,
    smoothed: Duration,
}

impl TimeSmoothing {
    pub fn new(config: TimeSmoothingConfig) -> Self {
        let window_size = config.window_size();

        Self {
            config,
            samples: Vec::with_capacity(window_size.get()),
            sorted_samples: Vec::with_capacity(window_size.get()),
            raw: Duration::ZERO,
            filtered_smoothed: Duration::ZERO,
            smoothed: Duration::ZERO,
        }
    }

    pub fn update(&mut self, delta: Duration) -> Duration {
        self.raw = delta;

        let (ignore, fallback_smoothed) = match self.config.delta_outlier_policy {
            DeltaOutlierPolicy::None => (false, delta),
            DeltaOutlierPolicy::Ignore {
                threshold,
                fallback_smoothed_delta,
            } => {
                let ignore = delta > threshold;
                let fallback_smoothed = if self.samples.is_empty() {
                    fallback_smoothed_delta
                } else {
                    self.smoothed_delta()
                };
                (ignore, fallback_smoothed)
            }
            DeltaOutlierPolicy::IgnoreAndUseRaw { threshold } => {
                let ignore = delta > threshold;
                (ignore, delta)
            }
        };
        if ignore || (self.samples.is_empty() && delta.is_zero()) {
            self.smoothed = fallback_smoothed;
            return self.smoothed_delta();
        }

        let startup_done = self.sorted_samples.len() >= self.config.window_size().get();

        self.samples.push(delta);

        if self.samples.len() > self.config.window_size().get() {
            self.samples.remove(0);
        }

        self.sorted_samples.clear();
        self.sorted_samples.extend(self.samples.iter().copied());
        self.sorted_samples.sort_unstable();

        let (start, end) = if self.sorted_samples.len() >= self.config.window_size().get() {
            (
                self.config.ignore_side_count,
                self.config.ignore_side_count + self.config.average_count.get(),
            )
        } else if self.sorted_samples.len() > self.config.average_count.get() {
            let excess = self.sorted_samples.len() - self.config.average_count.get();
            let ignore_left = excess / 2;
            let ignore_right = excess - ignore_left;

            (ignore_left, self.sorted_samples.len() - ignore_right)
        } else {
            (0, self.sorted_samples.len())
        };

        let average = self.sorted_samples[start..end]
            .iter()
            .copied()
            .sum::<Duration>()
            / (end - start) as u32;

        self.filtered_smoothed = if self.config.time_constant == 0.0 || !startup_done {
            average
        } else {
            let delta_secs = average.as_secs_f64();
            let alpha = 1.0 - (-delta_secs / self.config.time_constant).exp();

            let current = self.filtered_smoothed.as_secs_f64();
            let target = average.as_secs_f64();

            Duration::from_secs_f64(current + (alpha * (target - current)))
        };
        self.smoothed = self.filtered_smoothed;

        self.smoothed_delta()
    }

    pub fn samples(&self) -> &[Duration] {
        &self.samples
    }

    pub fn sorted_samples(&self) -> &[Duration] {
        &self.sorted_samples
    }

    pub fn config(&self) -> &TimeSmoothingConfig {
        &self.config
    }

    pub fn raw_delta(&self) -> Duration {
        self.raw
    }

    pub fn smoothed_delta(&self) -> Duration {
        self.smoothed
    }
}
