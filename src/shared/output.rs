use serde::{Deserialize, Serialize};

use super::input::{CommitBundle, ValidatorSet};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PreparedVerificationRequest {
    pub data_root_hex: String,
    pub height: Option<u64>,
    pub validator_set: ValidatorSet,
    pub commit: CommitBundle,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerifiedSignature {
    pub validator_address: String,
    pub voting_power: Option<u64>,
    pub accepted: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignatureVerificationState {
    pub checked_signatures: Vec<VerifiedSignature>,
    pub accepted_voting_power: u64,
    pub total_voting_power: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConsensusDecision {
    Accepted,
    Rejected,
    Undetermined,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConsensusVerificationResult {
    pub decision: ConsensusDecision,
    pub verified_data_root_hex: String,
    pub accepted_voting_power: u64,
    pub total_voting_power: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConsensusVerificationState {
    pub request_prepare: PreparedVerificationRequest,
    pub signature_verification: SignatureVerificationState,
    pub consensus_finalize: ConsensusVerificationResult,
}
