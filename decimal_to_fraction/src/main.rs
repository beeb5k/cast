fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        panic!("Please provide a decimal number");
    }

    for arg in &args[1..] {
        // let decimal_number = arg.parse::<f64>().expect("Invalid decimal number");

        let splited_args: Vec<_> = arg.split('.').collect();
        let (integer_part, fractional_part) = (splited_args[0], splited_args[1]);

        let numerator = format!("{integer_part}{fractional_part}")
            .parse::<u64>()
            .expect("Unable to parse numerator");

        let denominator = 10_u64.pow(fractional_part.len() as u32);
    }
}
