//! Exact provider-reported USD. Prices, token counts and time never determine this value.
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

const SCALE: u128 = 1_000_000_000_000_000_000;

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Usd(u128);

impl fmt::Debug for Usd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "USD {self}")
    }
}

impl Usd {
    pub const ZERO: Self = Self(0);
    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }
    pub fn remaining_after(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }
}

impl fmt::Display for Usd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fraction = format!("{:018}", self.0 % SCALE);
        write!(f, "{}", self.0 / SCALE)?;
        let digits = fraction.trim_end_matches('0');
        if !digits.is_empty() {
            write!(f, ".{digits}")?;
        }
        Ok(())
    }
}

impl FromStr for Usd {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        const INVALID: &str = "expected a nonnegative USD decimal, up to 18 fractional digits";
        if s.len() > 80 {
            return Err(INVALID);
        }
        let (s, power) = if let Some((s, e)) = s.split_once(['e', 'E']) {
            (s, e.parse::<i16>().map_err(|_| INVALID)? as i32)
        } else {
            (s, 0)
        };
        let (a, b) = s.split_once('.').unwrap_or((s, ""));
        if a.is_empty() || !a.bytes().chain(b.bytes()).all(|x| x.is_ascii_digit()) {
            return Err(INVALID);
        }
        let digits = format!("{a}{b}").parse::<u128>().map_err(|_| INVALID)?;
        let shift = 18 + power - b.len() as i32;
        let multiplier = 10u128.checked_pow(shift.unsigned_abs()).ok_or(INVALID)?;
        let n = if shift >= 0 {
            digits.checked_mul(multiplier).ok_or(INVALID)?
        } else if digits.is_multiple_of(multiplier) {
            digits / multiplier
        } else {
            return Err(INVALID);
        };
        // Leave headroom for exact aggregation of bounded documents.
        if n > 1_000_000_000_000 * SCALE {
            return Err(INVALID);
        }
        Ok(Self(n))
    }
}

impl Serialize for Usd {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
impl<'de> Deserialize<'de> for Usd {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChargeSource {
    OpenRouterUsageCost,
    OpenRouterGenerationTotalCost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Charge {
    pub usd: Usd,
    pub source: ChargeSource,
    /// Separate upstream billing may apply to requests routed using a linked key.
    pub upstream_byok: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_decimal_including_exponents_and_zeros() {
        for (text, expected) in [
            ("0.001234567890123456", "0.001234567890123456"),
            ("2.50", "2.5"),
            ("0.0", "0"),
            ("1234e-9", "0.000001234"),
            ("1.2e2", "120"),
        ] {
            assert_eq!(text.parse::<Usd>().unwrap().to_string(), expected);
        }
        let a = "0.1".parse::<Usd>().unwrap();
        assert_eq!(
            a.checked_add("0.2".parse().unwrap()).unwrap().to_string(),
            "0.3"
        );
        for bad in ["-3", "nan", "NaN", "-0.1", "1e-19", "1e1000", "1_000"] {
            assert!(bad.parse::<Usd>().is_err());
        }
    }
}
