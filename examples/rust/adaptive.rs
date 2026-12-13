//! Score a binary trace using two synchronized online predictors.
use std::process::ExitCode;

fn steps(bits: &str, order: usize) -> Result<Vec<(usize, usize)>, &'static str> {
    if order > 1 {
        return Err("order must be 0 or 1");
    }
    if bits.bytes().any(|b| b != b'0' && b != b'1') {
        return Err("expected a string of binary digits");
    }
    let mut counts = [[1, 1]; 3];
    let mut previous = 2;
    let mut result = Vec::with_capacity(bits.len());
    for byte in bits.bytes() {
        let symbol = usize::from(byte - b'0');
        let row = &mut counts[if order == 1 { previous } else { 2 }];
        result.push((row[symbol], row[0] + row[1]));
        row[symbol] += 1;
        previous = symbol;
    }
    Ok(result)
}

fn ideal_bits(bits: &str, order: usize) -> Result<f64, &'static str> {
    Ok(steps(bits, order)?
        .iter()
        .map(|&(n, d)| (d as f64 / n as f64).log2())
        .sum())
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() > 1 {
        eprintln!("usage: adaptive [BITS]");
        return ExitCode::from(2);
    }
    let sample = "01".repeat(16);
    let bits = args.first().unwrap_or(&sample);
    match (ideal_bits(bits, 0), ideal_bits(bits, 1)) {
        (Ok(p), Ok(q)) => {
            println!("symbols={}", bits.len());
            println!("order0_ideal_bits={p:.6}");
            println!("order1_ideal_bits={q:.6}");
            ExitCode::SUCCESS
        }
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn factorial(n: usize) -> u128 {
        (1..=n as u128).product()
    }

    fn batch_probability(bits: &[u8], order: usize) -> (u128, u128) {
        let row = |z, o| (factorial(z) * factorial(o), factorial(z + o + 1));
        if order == 0 {
            let z = bits.iter().filter(|&&b| b == b'0').count();
            return row(z, bits.len() - z);
        }
        let mut p = (1, if bits.is_empty() { 1 } else { 2 });
        for previous in [b'0', b'1'] {
            let followed_by = |symbol| {
                bits.windows(2)
                    .filter(|pair| pair[0] == previous && pair[1] == symbol)
                    .count()
            };
            let (n, d) = row(followed_by(b'0'), followed_by(b'1'));
            p = (p.0 * n, p.1 * d);
        }
        p
    }

    #[test]
    fn exhaustive_exact_probability_and_log_loss() {
        for length in 0..=10 {
            for mask in 0..(1 << length) {
                let bits: String = (0..length)
                    .map(|i| if mask & (1 << i) == 0 { '0' } else { '1' })
                    .collect();
                for order in 0..=1 {
                    let (n, d) = steps(&bits, order)
                        .unwrap()
                        .into_iter()
                        .fold((1u128, 1u128), |(a, b), (x, y)| (a * x as u128, b * y as u128));
                    let (x, y) = batch_probability(bits.as_bytes(), order);
                    assert_eq!(n * y, d * x, "{bits:?} order {order}");
                    let expected = (y as f64 / x as f64).log2();
                    assert!((ideal_bits(&bits, order).unwrap() - expected).abs() < 1e-11);
                }
            }
        }
    }

    #[test]
    fn examples_and_validation() {
        assert_eq!(steps("0101", 1).unwrap(), [(1, 2), (1, 2), (1, 2), (2, 3)]);
        let alternating = "01".repeat(16);
        assert!(ideal_bits(&alternating, 1).unwrap() < ideal_bits(&alternating, 0).unwrap());
        let constant = "0".repeat(32);
        assert!(ideal_bits(&constant, 1).unwrap() > ideal_bits(&constant, 0).unwrap());
        assert!(steps("100?1", 0).is_err());
        assert!(steps("", 2).is_err());
    }
}
