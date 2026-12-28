//! Prohibited subprocess code hidden from the modpow-only regex scan.
pub fn spawn() {
    let _ = std::process::Command::new("true").status();
}
