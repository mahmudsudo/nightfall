use nightfall_engine::{run_demo,verify_receipt_integrity,DemoConfig};
fn main(){
 let args:Vec<String>=std::env::args().skip(1).collect();
 let json=args.iter().any(|v|v=="--json");
 let cmd=args.iter().find(|v|!v.starts_with('-')).map(String::as_str).unwrap_or("help");
 match cmd{
  "demo"=>match run_demo(DemoConfig::default()){
   Ok(r)=>{let valid=verify_receipt_integrity(&r).unwrap_or(false);if json{println!("{}",serde_json::to_string_pretty(&r).expect("serialize receipt"));}else{println!("NIGHTFALL — Proof-Carrying Payment demo");println!("Receipt: {}",r.receipt_id);println!("Asset: {} / {}",r.intent.asset.chain.0,r.intent.asset.reference);println!("Amount: {} atomic units",r.intent.amount.atomic);println!("Risk: {} bps",r.risk.score_bps);println!("Decision: {:?}",r.decision.status);println!("Settlement: {:?}",r.settlement);println!("Integrity: {}",if valid{"valid"}else{"INVALID"});println!("Execution: none — simulation only");}if !valid{std::process::exit(2);}}
   Err(e)=>{eprintln!("nightfall: {e}");std::process::exit(1);}
  },
  _=>println!("NIGHTFALL\n\nCommands:\n  nightfall demo [--json]\n  nightfall help")
 }
}
