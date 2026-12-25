fn main() {
    let path = std::env::args().nth(1).expect("usage: verify_cli <path.dmod>");
    let report = diamond_dmod_core::verify_dmod_file(std::path::Path::new(&path));
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
    if report.status == diamond_dmod_core::VerificationStatus::Error {
        std::process::exit(1);
    }
}
