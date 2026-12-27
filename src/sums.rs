//! Sums of decimal numbers without the residue of binary arithmetic. Written out, a total takes
//! twelve significant digits, which hides the residue beside a large result but not beside a small
//! one: 1250.3 − 420.1 − 830.2 leaves −1.1e-13 instead of zero.

/// `value` to fourteen significant digits of `reach`, the largest number that went into it.
pub(crate) fn settle(value: f64, reach: f64) -> f64 {
    let decimals = 13.0 - reach.log10().floor();
    // Nothing but zeros has no digits to keep, and a number this large no decimals.
    if !decimals.is_finite() || decimals <= 0.0 {
        return value;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let decimals = decimals as usize;
    let settled: f64 = format!("{value:.decimals$}")
        .parse()
        .expect("a formatted float parses back");
    // Turns -0.0 into 0.0.
    settled + 0.0
}

/// A total that is added to step by step.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Running {
    total: f64,
    reach: f64,
}

impl Running {
    /// Adds `value` and returns the total.
    pub(crate) fn add(&mut self, value: f64) -> f64 {
        let total = self.total + value;
        self.reach = self.reach.max(value.abs()).max(total.abs());
        self.total = settle(total, self.reach);
        self.total
    }
}

/// The sum of `values`.
pub(crate) fn sum(values: impl Iterator<Item = f64>) -> f64 {
    let mut running = Running::default();
    values.fold(0.0, |_, value| running.add(value))
}

#[cfg(test)]
mod tests {
    use super::sum;

    #[test]
    fn terms_that_cancel_leave_zero_and_others_keep_their_digits() {
        let of = |values: &[f64]| sum(values.iter().copied()).to_string();
        assert_eq!(of(&[1250.3, -420.1, -830.2]), "0");
        assert_eq!(of(&[0.1, 0.2, -0.3]), "0");
        assert_eq!(of(&[1250.3, -420.1, -830.2, 0.001]), "0.001");
        assert_eq!(of(&[1e-9, 2e-9]), "0.000000003");
        assert_eq!(of(&[1_234_567_890_123.0, 1.0]), "1234567890124");
        assert_eq!(of(&[]), "0");
    }
}
