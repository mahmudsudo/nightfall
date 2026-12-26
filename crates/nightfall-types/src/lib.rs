use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChainId(pub String);
impl ChainId {
    pub fn new(v: impl Into<String>) -> Result<Self, DomainError> {
        let v = v.into();
        if v.trim().is_empty() { return Err(DomainError::EmptyIdentifier("chain_id")); }
        Ok(Self(v))
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AssetId { pub chain: ChainId, pub reference: String }
impl AssetId {
    pub fn new(chain: ChainId, reference: impl Into<String>) -> Result<Self, DomainError> {
        let reference = reference.into();
        if reference.trim().is_empty() { return Err(DomainError::EmptyIdentifier("asset_reference")); }
        Ok(Self { chain, reference })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money { pub atomic: u128, pub decimals: u8 }
impl Money {
    pub fn new(atomic: u128, decimals: u8) -> Self { Self { atomic, decimals } }
    pub fn checked_add(self, rhs: Self) -> Result<Self, DomainError> {
        if self.decimals != rhs.decimals { return Err(DomainError::DecimalMismatch); }
        Ok(Self::new(self.atomic.checked_add(rhs.atomic).ok_or(DomainError::AmountOverflow)?, self.decimals))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum EvidenceLevel { Observed, Corroborated, CryptographicallyVerified }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceReference { pub source: String, pub observed_at: DateTime<Utc>, pub level: EvidenceLevel, pub digest: Option<String> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinancialObservation { pub id: Uuid, pub subject: String, pub metric: String, pub value: String, pub unit: String, pub observed_at: DateTime<Utc>, pub evidence: EvidenceReference }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentIntent { pub id: Uuid, pub payer: String, pub payee: String, pub asset: AssetId, pub amount: Money, pub purpose: String, pub created_at: DateTime<Utc> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinancialQuote { pub id: Uuid, pub intent_id: Uuid, pub asset: AssetId, pub amount: Money, pub fee: Money, pub total: Money, pub provider: String, pub quoted_at: DateTime<Utc>, pub expires_at: DateTime<Utc> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RiskAssessment { pub id: Uuid, pub intent_id: Uuid, pub score_bps: u16, pub flags: Vec<String>, pub assessed_at: DateTime<Utc>, pub evidence: Vec<EvidenceReference> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionPolicy { pub id: Uuid, pub name: String, pub allowed_chains: Vec<ChainId>, pub allowed_assets: Vec<AssetId>, pub max_payment_atomic: u128, pub max_risk_bps: u16, pub require_human_approval_above_atomic: Option<u128> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum DecisionStatus { Authorized, RequiresApproval, Rejected }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionDecision { pub id: Uuid, pub intent_id: Uuid, pub quote_id: Uuid, pub risk_assessment_id: Uuid, pub policy_id: Uuid, pub status: DecisionStatus, pub reasons: Vec<String>, pub decided_at: DateTime<Utc> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum SettlementStatus { NotExecuted, Simulated, Pending, Confirmed, Finalized, Failed }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentReceipt { pub schema_version: String, pub receipt_id: Uuid, pub intent: PaymentIntent, pub quote: FinancialQuote, pub risk: RiskAssessment, pub decision: ExecutionDecision, pub settlement: SettlementStatus, pub execution_reference: Option<String>, pub issued_at: DateTime<Utc>, pub integrity_hash: String }
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("{0} must not be empty")] EmptyIdentifier(&'static str),
    #[error("money decimal precision mismatch")] DecimalMismatch,
    #[error("amount overflow")] AmountOverflow,
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn checked_arithmetic_rejects_overflow() {
  assert_eq!(Money::new(10,6).checked_add(Money::new(5,6)).unwrap(),Money::new(15,6));
  assert_eq!(Money::new(u128::MAX,6).checked_add(Money::new(1,6)),Err(DomainError::AmountOverflow));
 }
 #[test] fn asset_identity_is_chain_scoped() {
  let a=AssetId::new(ChainId::new("eip155:1").unwrap(),"0xabc").unwrap();
  let b=AssetId::new(ChainId::new("solana:mainnet-beta").unwrap(),"0xabc").unwrap();
  assert_ne!(a,b);
 }
}
