use nightfall_engine::{DemoConfig, run_demo, verify_receipt_integrity};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json_output = args.iter().any(|value| value == "--json");
    let command = args
        .iter()
        .find(|value| !value.starts_with('-'))
        .map(String::as_str)
        .unwrap_or("help");

    match command {
        "demo" => match run_demo(DemoConfig::default()) {
            Ok(receipt) => {
                let valid = verify_receipt_integrity(&receipt).unwrap_or(false);
                if json_output {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&receipt).expect("serialize receipt")
                    );
                } else {
                    println!("NIGHTFALL — Proof-Carrying Payment demo");
                    println!("Receipt: {}", receipt.receipt_id);
                    println!(
                        "Asset: {} / {}",
                        receipt.intent.asset.chain.0, receipt.intent.asset.reference
                    );
                    println!("Amount: {} atomic units", receipt.intent.amount.atomic);
                    println!("Risk: {} bps", receipt.risk.score_bps);
                    println!("Decision: {:?}", receipt.decision.status);
                    println!("Settlement: {:?}", receipt.settlement);
                    println!(
                        "Integrity: {}",
                        if valid { "valid" } else { "INVALID" }
                    );
                    println!("Execution: none — simulation only");
                }
                if !valid {
                    std::process::exit(2);
                }
            }
            Err(error) => {
                eprintln!("nightfall: {error}");
                std::process::exit(1);
            }
        },
        _ => println!("NIGHTFALL\n\nCommands:\n  nightfall demo [--json]\n  nightfall help"),
    }
}
