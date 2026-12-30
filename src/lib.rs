pub fn england_sdlt(price: u64, first_time_buyer: bool, additional: bool) -> u64 {
    let bands: &[(u64, f64)] = if first_time_buyer && price <= 500_000 {
        &[(300_000, 0.0), (500_000, 0.05)]
    } else {
        &[(125_000, 0.0), (250_000, 0.02), (925_000, 0.05), (1_500_000, 0.10), (u64::MAX, 0.12)]
    };
    let mut tax = 0.0_f64;
    let mut prev = 0_u64;
    for &(cap, rate) in bands {
        if price > prev {
            tax += (price.min(cap) - prev) as f64 * rate;
            prev = cap;
        }
    }
    if additional && price >= 40_000 { tax += price as f64 * 0.05; }
    tax.round() as u64
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_standard_325k() { assert_eq!(england_sdlt(325_000, false, false), 6_250); }
}
