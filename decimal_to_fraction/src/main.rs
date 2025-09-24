fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        panic!("Please provide a decimal number");
    }

    for arg in &args[1..] {
        let split_args: Vec<_> = arg.split('.').collect();
        let (integer_part, fractional_part) = (split_args[0], split_args[1]);

        let numerator = format!("{integer_part}{fractional_part}")
            .parse::<u64>()
            .expect("Unable to parse numerator");

        let denominator = 10_u64.pow(fractional_part.len() as u32);

        let gcd = greatest_common_divisor(numerator, denominator);
        let fraction = (numerator / gcd, denominator / gcd);

        println!(
            "The fraction for the decimal {arg} is {}/{} (GCD = {gcd})",
            fraction.0, fraction.1
        )
    }
}

fn greatest_common_divisor(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}
