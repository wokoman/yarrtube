use crate::domain::shared::ValidationError;

/// Probability at or above which a decision model's answer is `yes`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Threshold(f64);

impl Threshold {
    /// `Threshold must be between 0 and 1 (got <value>)`
    pub fn new(value: f64) -> Result<Self, ValidationError> {
        match (0.0..=1.0).contains(&value) {
            true => Ok(Self(value)),
            false => Err(ValidationError(format!(
                "Threshold must be between 0 and 1 (got {value})"
            ))),
        }
    }

    pub fn value(&self) -> f64 {
        self.0
    }
}

impl Default for Threshold {
    /// The eval's recommendation: 9 of 9 categories pass at 0.55.
    fn default() -> Self {
        Self(0.55)
    }
}
