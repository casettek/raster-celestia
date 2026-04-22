use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CelestiaClientSpec {
    pub rpc_url: String,
    pub network_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConsensusVerificationRequest {
    pub data_root_hex: String,
    pub height: Option<u64>,
    pub validator_set: ValidatorSet,
    pub commit: CommitBundle,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ValidatorSet {
    pub validators: Vec<ValidatorInfo>,
    pub total_voting_power: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ValidatorInfo {
    pub address: String,
    pub public_key_base64: String,
    pub voting_power: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommitBundle {
    pub block_id: Option<String>,
    pub signatures: Vec<ValidatorSignature>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ValidatorSignature {
    pub validator_address: String,
    pub signature_base64: String,
    pub signed_data_root_hex: String,
    pub timestamp_rfc3339: Option<String>,
}
