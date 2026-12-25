//! Alcohol amounts. Everything is stored as grams of pure alcohol, so changing
//! the unit setting only changes what is displayed.

use serde::{Deserialize, Serialize};

/// Grams of pure alcohol in one UK unit (10 ml).
const UK_UNIT_GRAMS: f64 = 8.0;
/// Grams of pure alcohol in one US standard drink.
const US_DRINK_GRAMS: f64 = 14.0;
/// Largest single entry accepted. Anything above this is almost certainly a typo.
const MAX_AMOUNT: f64 = 200.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UnitSystem {
    #[default]
    Uk,
    Us,
}

impl UnitSystem {
    pub const ALL: [Self; 2] = [Self::Uk, Self::Us];

    pub fn grams_per_unit(self) -> f64 {
        match self {
            Self::Uk => UK_UNIT_GRAMS,
            Self::Us => US_DRINK_GRAMS,
        }
    }

    pub fn to_grams(self, amount: f64) -> f64 {
        amount * self.grams_per_unit()
    }

    pub fn amount_in(self, grams: f64) -> f64 {
        grams / self.grams_per_unit()
    }

    pub fn setting_label(self) -> &'static str {
        match self {
            Self::Uk => "UK units (8 g)",
            Self::Us => "US standard drinks (14 g)",
        }
    }

    /// Plural noun, as used beside the amount box.
    pub fn plural(self) -> &'static str {
        match self {
            Self::Uk => "units",
            Self::Us => "US drinks",
        }
    }

    /// An amount of alcohol in words, such as "1 unit" or "2.5 US drinks".
    pub fn describe(self, grams: f64) -> String {
        let text = format_amount(self.amount_in(grams));
        let noun = match (self, text.as_str()) {
            (Self::Uk, "1") => "unit",
            (Self::Us, "1") => "US drink",
            _ => self.plural(),
        };
        format!("{text} {noun}")
    }
}

/// Up to two decimals, without trailing zeros.
pub fn format_amount(amount: f64) -> String {
    if amount > 0.0 && amount < 0.01 {
        return "<0.01".to_owned();
    }
    let text = format!("{amount:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Reads what someone typed into the amount box.
pub fn parse_amount(input: &str) -> Result<f64, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("Enter how much you drank.".to_owned());
    }
    let amount: f64 = input
        .replace(',', ".")
        .parse()
        .ok()
        .filter(|amount: &f64| amount.is_finite())
        .ok_or("Use a number, such as 2 or 1.5.")?;
    if amount <= 0.0 {
        Err("The amount must be more than 0.".to_owned())
    } else if amount > MAX_AMOUNT {
        Err(format!(
            "{} is the most one entry can hold. Check the number.",
            format_amount(MAX_AMOUNT)
        ))
    } else {
        Ok(amount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_shot_is_one_unit() {
        assert_eq!(UnitSystem::Uk.to_grams(1.0), 8.0);
        assert_eq!(UnitSystem::Us.to_grams(1.0), 14.0);
    }

    #[test]
    fn switching_units_converts_the_display_only() {
        let grams = UnitSystem::Uk.to_grams(7.0);
        assert_eq!(UnitSystem::Uk.describe(grams), "7 units");
        assert_eq!(UnitSystem::Us.describe(grams), "4 US drinks");
    }

    #[test]
    fn describes_singular_and_decimal_amounts() {
        assert_eq!(UnitSystem::Uk.describe(8.0), "1 unit");
        assert_eq!(UnitSystem::Us.describe(14.0), "1 US drink");
        assert_eq!(UnitSystem::Uk.describe(20.0), "2.5 units");
        assert_eq!(UnitSystem::Uk.describe(800.0), "100 units");
        assert_eq!(UnitSystem::Uk.describe(0.01), "<0.01 units");
    }

    #[test]
    fn accepts_valid_amounts() {
        assert_eq!(parse_amount(" 2 "), Ok(2.0));
        assert_eq!(parse_amount("1.5"), Ok(1.5));
        assert_eq!(parse_amount("1,5"), Ok(1.5));
    }

    #[test]
    fn rejects_invalid_amounts() {
        for bad in [
            "", "  ", "0", "-1", "abc", "NaN", "inf", "1e999", "201", "1.2.3",
        ] {
            assert!(parse_amount(bad).is_err(), "{bad:?} was accepted");
        }
    }
}
