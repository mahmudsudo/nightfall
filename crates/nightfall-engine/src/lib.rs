use chrono::{Duration, Utc};
use nightfall_types::*;
use serde::Serialize;
use sha2::{Digest, Sha256};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct DemoConfig { pub max_payment_atomic: u128, pub max_risk_bps: u16, pub fee_bps: u16, pub quote_ttl_seconds: i64 }
impl Default for DemoConfig {
 fn default()->Self { Self { max_payment_atomic:5_000_000,max_risk_bps:2_500,fee_bps:10,quote_ttl_seconds:60 } }
}
#[derive(Debug, Error)]
pub enum EngineError {
 #[error(transparent)] Domain(#[from] DomainError),
 #[error("serialization failed: {0}")] Serialization(#[from] serde_json::Error),
 #[error("invalid fee basis points: {0}")] InvalidFee(u16),
 #[error("quote lifetime must be positive")] InvalidQuoteTtl,
}
pub fn run_demo(c:DemoConfig)->Result<PaymentReceipt,EngineError>{
 if c.fee_bps>10_000{return Err(EngineError::InvalidFee(c.fee_bps));}
 if c.quote_ttl_seconds<=0{return Err(EngineError::InvalidQuoteTtl);}
 let now=Utc::now();
 let chain=ChainId::new("eip155:11155111")?;
 let asset=AssetId::new(chain.clone(),"0x0000000000000000000000000000000000000001")?;
 let intent=PaymentIntent{id:Uuid::new_v4(),payer:"agent:nightfall-demo".into(),payee:"merchant:example".into(),asset:asset.clone(),amount:Money::new(1_250_000,6),purpose:"demo:vendor-invoice".into(),created_at:now};
 let fee=Money::new(intent.amount.atomic.checked_mul(c.fee_bps as u128).ok_or(DomainError::AmountOverflow)?/10_000,intent.amount.decimals);
 let total=intent.amount.checked_add(fee)?;
 let quote=FinancialQuote{id:Uuid::new_v4(),intent_id:intent.id,asset:asset.clone(),amount:intent.amount,fee,total,provider:"nightfall:demo-quote-provider".into(),quoted_at:now,expires_at:now+Duration::seconds(c.quote_ttl_seconds)};
 let evidence=EvidenceReference{source:"nightfall:deterministic-demo".into(),observed_at:now,level:EvidenceLevel::Observed,digest:None};
 let risk=RiskAssessment{id:Uuid::new_v4(),intent_id:intent.id,score_bps:350,flags:vec!["simulation_only".into(),"single_source_quote".into()],assessed_at:now,evidence:vec![evidence]};
 let policy=ExecutionPolicy{id:Uuid::new_v4(),name:"demo-conservative".into(),allowed_chains:vec![chain],allowed_assets:vec![asset],max_payment_atomic:c.max_payment_atomic,max_risk_bps:c.max_risk_bps,require_human_approval_above_atomic:Some(2_000_000)};
 let decision=evaluate_policy(&intent,&quote,&risk,&policy,now);
 let settlement=if decision.status==DecisionStatus::Authorized{SettlementStatus::Simulated}else{SettlementStatus::NotExecuted};
 let mut receipt=PaymentReceipt{schema_version:"nightfall.pcp.v1".into(),receipt_id:Uuid::new_v4(),intent,quote,risk,decision,settlement,execution_reference:None,issued_at:now,integrity_hash:String::new()};
 receipt.integrity_hash=digest(&receipt)?;
 Ok(receipt)
}
pub fn evaluate_policy(i:&PaymentIntent,q:&FinancialQuote,r:&RiskAssessment,p:&ExecutionPolicy,now:chrono::DateTime<Utc>)->ExecutionDecision{
 let mut reasons=Vec::new();
 if !p.allowed_chains.contains(&i.asset.chain){reasons.push("chain_not_allowed".into());}
 if !p.allowed_assets.contains(&i.asset){reasons.push("asset_not_allowed".into());}
 if i.amount.atomic>p.max_payment_atomic{reasons.push("payment_limit_exceeded".into());}
 if r.score_bps>p.max_risk_bps{reasons.push("risk_limit_exceeded".into());}
 if q.intent_id!=i.id||q.asset!=i.asset||q.amount!=i.amount{reasons.push("quote_intent_mismatch".into());}
 if q.expires_at<=now{reasons.push("quote_expired".into());}
 if q.amount.checked_add(q.fee).map(|v|v!=q.total).unwrap_or(true){reasons.push("quote_total_invalid".into());}
 if r.intent_id!=i.id{reasons.push("risk_intent_mismatch".into());}
 let status=if !reasons.is_empty(){DecisionStatus::Rejected}
 else if p.require_human_approval_above_atomic.is_some_and(|v|i.amount.atomic>v){reasons.push("human_approval_required".into());DecisionStatus::RequiresApproval}
 else{DecisionStatus::Authorized};
 ExecutionDecision{id:Uuid::new_v4(),intent_id:i.id,quote_id:q.id,risk_assessment_id:r.id,policy_id:p.id,status,reasons,decided_at:now}
}
fn digest(r:&PaymentReceipt)->Result<String,serde_json::Error>{
 #[derive(Serialize)] struct View<'a>{schema_version:&'a str,receipt_id:Uuid,intent:&'a PaymentIntent,quote:&'a FinancialQuote,risk:&'a RiskAssessment,decision:&'a ExecutionDecision,settlement:&'a SettlementStatus,execution_reference:&'a Option<String>,issued_at:chrono::DateTime<Utc>}
 let v=View{schema_version:&r.schema_version,receipt_id:r.receipt_id,intent:&r.intent,quote:&r.quote,risk:&r.risk,decision:&r.decision,settlement:&r.settlement,execution_reference:&r.execution_reference,issued_at:r.issued_at};
 Ok(hex::encode(Sha256::digest(serde_json::to_vec(&v)?)))
}
pub fn verify_receipt_integrity(r:&PaymentReceipt)->Result<bool,EngineError>{Ok(digest(r)?==r.integrity_hash)}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn demo_receipt_integrity_and_simulation(){let r=run_demo(DemoConfig::default()).unwrap();assert_eq!(r.decision.status,DecisionStatus::Authorized);assert_eq!(r.settlement,SettlementStatus::Simulated);assert!(verify_receipt_integrity(&r).unwrap());}
 #[test]fn policy_rejects_over_limit(){let r=run_demo(DemoConfig{max_payment_atomic:100,..DemoConfig::default()}).unwrap();assert_eq!(r.decision.status,DecisionStatus::Rejected);assert_eq!(r.settlement,SettlementStatus::NotExecuted);}
 #[test]fn tampering_is_detected(){let mut r=run_demo(DemoConfig::default()).unwrap();r.intent.purpose="tampered".into();assert!(!verify_receipt_integrity(&r).unwrap());}
 #[test]fn human_approval_is_required(){let r=run_demo(DemoConfig::default()).unwrap();let p=ExecutionPolicy{id:Uuid::new_v4(),name:"approval".into(),allowed_chains:vec![r.intent.asset.chain.clone()],allowed_assets:vec![r.intent.asset.clone()],max_payment_atomic:5_000_000,max_risk_bps:2_500,require_human_approval_above_atomic:Some(1_000_000)};let d=evaluate_policy(&r.intent,&r.quote,&r.risk,&p,Utc::now());assert_eq!(d.status,DecisionStatus::RequiresApproval);}
 #[test]fn invalid_fee_rejected(){assert!(matches!(run_demo(DemoConfig{fee_bps:10_001,..DemoConfig::default()}),Err(EngineError::InvalidFee(10_001))));}
}
