use super::Error;
use modelshot_core::{
    bench::Plan,
    study::{Model, Response},
};

#[derive(Default, Debug, Clone)]
pub struct Estimate {
    pub requests: u64,
    pub estimated_input: u64,
    pub max_output: u64,
    pub reservation_micros: Option<u64>,
}

fn input_bytes(m: &Model, prompt: &str) -> u64 {
    prompt.len() as u64 + m.system_prompt.as_deref().map_or(0, str::len) as u64
}

pub(crate) fn reservation(m: &Model, prompt: &str) -> Result<Option<u64>, Error> {
    // Deliberately reserve a token per UTF-8 byte plus room for provider wrappers.
    // Unknown tokenizers, provider-added tokens or rates can still exceed this.
    m.prices
        .map(|prices| {
            prices
                .quote(
                    input_bytes(m, prompt) + 512,
                    u64::from(m.max_output_tokens.unwrap_or_default()),
                )
                .ok_or(Error::Price)
        })
        .transpose()
}

pub fn estimate(m: &Model, plan: &Plan) -> Result<Estimate, Error> {
    m.validate()?;
    let mut result = Estimate {
        reservation_micros: m.prices.map(|_| 0),
        ..Default::default()
    };
    let times = u64::from(plan.repeats) * (1 + u64::from(m.retries));
    for task in &plan.tasks {
        result.requests += times;
        result.estimated_input += input_bytes(m, &task.prompt).div_ceil(4) * times;
        result.max_output += u64::from(m.max_output_tokens.unwrap_or_default()) * times;
        if let Some(price) = reservation(m, &task.prompt)? {
            result.reservation_micros = Some(
                result
                    .reservation_micros
                    .unwrap_or_default()
                    .checked_add(price.checked_mul(times).ok_or(Error::Price)?)
                    .ok_or(Error::Price)?,
            );
        }
    }
    Ok(result)
}

pub(crate) struct Budget {
    remaining: Option<u64>,
}

impl Budget {
    pub fn new(m: &Model) -> Self {
        Self {
            remaining: m.budget_micros,
        }
    }
    pub fn reserve(&mut self, amount: Option<u64>) -> bool {
        if let Some(balance) = &mut self.remaining {
            let Some(left) = amount.and_then(|charge| balance.checked_sub(charge)) else {
                return false;
            };
            *balance = left;
        }
        true
    }

    pub fn reconcile(&mut self, reserved: Option<u64>, response: &Response) {
        // Keep the reservation even on an uncertain failure. Stop after an overrun.
        if let (Some(held), Some(cost)) = (reserved, response.usage.estimated_cost_micros)
            && cost > held
        {
            self.remaining = Some(0);
        }
    }
}

pub fn parse_usd(s: &str) -> Result<u64, Error> {
    let (a, b) = s.split_once('.').unwrap_or((s, ""));
    if a.is_empty() || b.len() > 6 || !a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()) {
        return Err(Error::Price);
    }
    let major = a.parse::<u64>().map_err(|_| Error::Price)?;
    let minor = format!("{b:0<6}")
        .parse::<u64>()
        .map_err(|_| Error::Price)?;
    major
        .checked_mul(1_000_000)
        .and_then(|v| v.checked_add(minor))
        .ok_or(Error::Price)
}

pub fn usd(micros: u64) -> String {
    format!("${}.{:06}", micros / 1_000_000, micros % 1_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_decimal_and_budget() {
        assert_eq!(parse_usd("0.000001").unwrap(), 1);
        assert_eq!(parse_usd("3.29").unwrap(), 3_290_000);
        assert_eq!(usd(1), "$0.000001");
        for bad in ["-3", "nan", "2.0000001", "2e-6", "18446744073709551615"] {
            assert!(parse_usd(bad).is_err());
        }
        let mut b = Budget { remaining: Some(9) };
        assert!(b.reserve(Some(8)));
        assert!(!b.reserve(Some(2)));
        assert!(!b.reserve(None));
        assert!(b.reserve(Some(1)));
    }
}
