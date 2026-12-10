//! Validation rules shared by several forms.

use laravel::validation::{Field, RuleError, ValidationRule};

use crate::support::transformations::Transformation;

/// Accepts a transformation string, such as `c_fill,w_400/e_grayscale`, with the parser's own message.
pub struct ValidTransformation {
    presets: bool,
}

impl ValidTransformation {
    pub const fn new() -> Self {
        Self { presets: true }
    }

    /// For presets themselves, which can't chain other presets.
    pub const fn without_presets() -> Self {
        Self { presets: false }
    }
}

impl Default for ValidTransformation {
    fn default() -> Self {
        Self::new()
    }
}

impl ValidationRule for ValidTransformation {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(input) = field.value.and_then(|value| value.as_str()) else {
            return Err(field.reject("The :attribute must be a transformation string."));
        };

        let parsed = Transformation::parse(input).and_then(|parsed| {
            if self.presets {
                Ok(parsed)
            } else {
                parsed.without_presets()
            }
        });

        parsed.map(drop).map_err(|error| field.reject(error.to_string()))
    }
}
