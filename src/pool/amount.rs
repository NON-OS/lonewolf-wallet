// LØNEWOLF · the NØNOS shielded pool from a terminal
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Amounts, read and shown exactly. A typed decimal becomes base units with
//! no rounding at all: one decimal past what the asset holds is refused, and
//! so is an amount that is not a whole number of units of the pool. What is
//! shown is cut, never rounded up, so a screen never shows more than is held.

/// `text`, a decimal like "0.25", in base units of an asset of `decimals`.
pub fn base_of(text: &str, decimals: u32) -> Result<u128, String> {
    let bad = || match text.contains(',') {
        true => format!("{text} is not an amount; write decimals with a dot: {}", text.replace(',', ".")),
        false => format!("{text} is not an amount."),
    };
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if (whole.is_empty() && part.is_empty()) || !digits(whole) || !digits(part) {
        return Err(bad());
    }
    if part.len() > decimals as usize {
        return Err(format!("{text} has more decimals than the asset holds ({decimals})."));
    }
    let one = 10u128.checked_pow(decimals).ok_or_else(bad)?;
    let whole: u128 = if whole.is_empty() { 0 } else { whole.parse().map_err(|_| bad())? };
    let scale = 10u128.checked_pow(decimals.saturating_sub(part.len() as u32)).ok_or_else(bad)?;
    let part: u128 = if part.is_empty() { 0 } else { part.parse().map_err(|_| bad())? };
    whole.checked_mul(one).and_then(|w| part.checked_mul(scale).and_then(|p| w.checked_add(p))).ok_or_else(bad)
}

/// Whole units of the pool in `base`, refused when `base` is not a multiple.
pub fn units_of(base: u128, unit: u128, decimals: u32) -> Result<u64, String> {
    if unit == 0 || base == 0 {
        return Err(String::from("The amount is zero."));
    }
    if base.checked_rem(unit) != Some(0) {
        let step = shown(unit, decimals, decimals);
        let step = if step.contains('.') { step.trim_end_matches('0').trim_end_matches('.') } else { &step };
        return Err(format!(
            "The pool counts this asset in steps of {step}; the amount is not a whole number of steps."
        ));
    }
    u64::try_from(base.checked_div(unit).unwrap_or(0))
        .map_err(|_| String::from("The amount is more than the pool takes."))
}

/// `base` units of an asset of `decimals`, cut to `places` decimals.
pub fn shown(base: u128, decimals: u32, places: u32) -> String {
    let one = 10u128.checked_pow(decimals).unwrap_or(1);
    let places = places.min(decimals);
    let step = 10u128.checked_pow(decimals.saturating_sub(places)).unwrap_or(1);
    let whole = base.checked_div(one).unwrap_or(0);
    let part = base.checked_rem(one).and_then(|r| r.checked_div(step)).unwrap_or(0);
    if whole == 0 && part == 0 && base > 0 {
        return format!("<0.{}1", "0".repeat((places as usize).saturating_sub(1)));
    }
    if places == 0 {
        format!("{whole}")
    } else {
        format!("{whole}.{part:0width$}", width = places as usize)
    }
}

#[cfg(test)]
#[path = "amount_test.rs"]
mod tests;
