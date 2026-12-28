//! Frozen command line entry point of the slow baseline implementation.
//!
//! It accepts exactly the same protocol as `montmoth-cli` so that the
//! verifier can compare both implementations through the same external
//! interface.

use montmoth::bench::measure;
use montmoth::bigint::BigUint;

fn parse_hex(text: &str) -> BigUint {
    match BigUint::from_hex(text) {
        Ok(value) => value,
        Err(message) => {
            eprintln!("bad hexadecimal argument: {}", message);
            std::process::exit(2);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: montmoth-baseline-cli <modpow|mul-mod|bench> ...");
        std::process::exit(2);
    }
    match args[1].as_str() {
        "modpow" => {
            let a = parse_hex(&args[2]);
            let e = parse_hex(&args[3]);
            let n = parse_hex(&args[4]);
            let out = montmoth::baseline::modpow(&a, &e, &n);
            println!("{}", out.to_hex());
        }
        "mul-mod" => {
            let a = parse_hex(&args[2]);
            let b = parse_hex(&args[3]);
            let n = parse_hex(&args[4]);
            let out = montmoth::baseline::mul_mod(&a, &b, &n);
            println!("{}", out.to_hex());
        }
        "bench" => {
            let n = parse_hex(&args[2]);
            let a = parse_hex(&args[3]);
            let e = parse_hex(&args[4]);
            let iters: u32 = args[5].parse().unwrap_or(1);
            let elapsed = measure(montmoth::baseline::modpow, &n, &a, &e, iters);
            println!("{} {}", iters, elapsed);
        }
        other => {
            eprintln!("unknown subcommand: {}", other);
            std::process::exit(2);
        }
    }
}
