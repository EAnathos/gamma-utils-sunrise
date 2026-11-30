//! Pure brightness arithmetic for the future Sunrise hooks.
//!
//! This is clean-room code derived from the public feature description of Gamma Utils.
//! No source code, icons, translations or data files from the original project are copied.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GammaLimits {
    pub min: f32,
    pub max: f32,
}

impl GammaLimits {
    /// Build limits, swapping reversed bounds so callers cannot create an empty range.
    pub fn new(min: f32, max: f32) -> Self {
        if min <= max {
            Self { min, max }
        } else {
            Self { min: max, max: min }
        }
    }

    /// Clamp a requested percentage. Non-finite input falls back to the lower bound.
    pub fn clamp(self, value: f32) -> f32 {
        if value.is_finite() {
            value.clamp(self.min, self.max)
        } else {
            self.min
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StepDirection {
    Increase,
    Decrease,
}

/// Apply a configured step to the current percentage and clamp it to the limits.
pub fn step(current: f32, amount: f32, direction: StepDirection, limits: GammaLimits) -> f32 {
    let magnitude = if amount.is_finite() { amount.abs() } else { 0.0 };
    let next = match direction {
        StepDirection::Increase => current + magnitude,
        StepDirection::Decrease => current - magnitude,
    };
    limits.clamp(next)
}

/// Resolve the target percentage for a toggle without reading game state.
pub fn toggle(default: f32, toggled: f32, active: bool, limits: GammaLimits) -> f32 {
    limits.clamp(if active { toggled } else { default })
}

/// Linear interpolation for a smooth transition. Progress is clamped to `0..=1`.
pub fn transition(from: f32, to: f32, progress: f32) -> f32 {
    if !from.is_finite() || !to.is_finite() {
        return from;
    }
    let t = if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        1.0
    };
    from + (to - from) * t
}

#[cfg(test)]
mod tests {
    use super::{step, toggle, transition, GammaLimits, StepDirection};

    fn limits() -> GammaLimits {
        GammaLimits::new(-100.0, 200.0)
    }

    #[test]
    fn clamps_to_bounds() {
        assert_eq!(limits().clamp(500.0), 200.0);
        assert_eq!(limits().clamp(-500.0), -100.0);
        assert_eq!(limits().clamp(42.0), 42.0);
    }

    #[test]
    fn reversed_bounds_are_swapped() {
        assert_eq!(GammaLimits::new(200.0, -100.0), limits());
    }

    #[test]
    fn non_finite_input_uses_lower_bound() {
        assert_eq!(limits().clamp(f32::NAN), -100.0);
        assert_eq!(limits().clamp(f32::INFINITY), -100.0);
    }

    #[test]
    fn steps_up_and_down() {
        assert_eq!(step(100.0, 10.0, StepDirection::Increase, limits()), 110.0);
        assert_eq!(step(100.0, 10.0, StepDirection::Decrease, limits()), 90.0);
        assert_eq!(step(199.0, 10.0, StepDirection::Increase, limits()), 200.0);
    }

    #[test]
    fn toggle_selects_the_target() {
        assert_eq!(toggle(100.0, 150.0, true, limits()), 150.0);
        assert_eq!(toggle(100.0, 150.0, false, limits()), 100.0);
    }

    #[test]
    fn transition_interpolates_and_clamps() {
        assert_eq!(transition(100.0, 200.0, 0.5), 150.0);
        assert_eq!(transition(100.0, 200.0, -1.0), 100.0);
        assert_eq!(transition(100.0, 200.0, 2.0), 200.0);
    }
}
