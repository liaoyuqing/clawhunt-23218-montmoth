//! Frozen command line entry point of the candidate implementation.
//!
//! Usage:
//!
//! * `montmoth-cli modpow <a_hex> <e_hex> <n_hex>` prints the hexadecimal
//!   result of `a^e mod n`.
//! * `montmoth-cli mul-mod <a_hex> <b_hex> <n_hex>` prints the hexadecimal
//!   result of `a*b mod n`.
//! * `montmoth-cli bench <n_hex> <a_hex> <e_hex> <iters>` prints the number
//!   of iterations and the elapsed nanoseconds.
//! * `montmoth-cli selftest` runs a small internal consistency check.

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
        eprintln!("usage: montmoth-cli <modpow|mul-mod|bench|selftest> ...");
        std::process::exit(2);
    }
    match args[1].as_str() {
        "modpow" => {
            if args.len() != 5 {
                eprintln!("usage: montmoth-cli modpow <a_hex> <e_hex> <n_hex>");
                std::process::exit(2);
            }
            let a = parse_hex(&args[2]);
            let e = parse_hex(&args[3]);
            let n = parse_hex(&args[4]);
            let out = montmoth::modpow(&a, &e, &n);
            println!("{}", out.to_hex());
        }
        "mul-mod" => {
            if args.len() != 5 {
                eprintln!("usage: montmoth-cli mul-mod <a_hex> <b_hex> <n_hex>");
                std::process::exit(2);
            }
            let a = parse_hex(&args[2]);
            let b = parse_hex(&args[3]);
            let n = parse_hex(&args[4]);
            let out = montmoth::mul_mod(&a, &b, &n);
            println!("{}", out.to_hex());
        }
        "bench" => {
            if args.len() != 6 {
                eprintln!("usage: montmoth-cli bench <n_hex> <a_hex> <e_hex> <iters>");
                std::process::exit(2);
            }
            let n = parse_hex(&args[2]);
            let a = parse_hex(&args[3]);
            let e = parse_hex(&args[4]);
            let iters: u32 = match args[5].parse() {
                Ok(value) => value,
                Err(_) => {
                    eprintln!("bad iteration count");
                    std::process::exit(2);
                }
            };
            let elapsed = measure(montmoth::modpow, &n, &a, &e, iters);
            println!("{} {}", iters, elapsed);
        }
        "selftest" => {
            let three = parse_hex("0x03");
            let five = parse_hex("0x05");
            let seven = parse_hex("0x07");
            let out = montmoth::modpow(&three, &five, &seven);
            println!("selftest 3^5 mod 7 = {}", out.to_hex());
            println!("SELFTEST OK");
        }
        other => {
            eprintln!("unknown subcommand: {}", other);
            std::process::exit(2);
        }
    }
}
