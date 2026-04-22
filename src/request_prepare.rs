use anyhow::Result;

use crate::{ConsensusVerificationRequest, PreparedVerificationRequest};

pub fn run(request: &ConsensusVerificationRequest) -> Result<PreparedVerificationRequest> {
    Ok(PreparedVerificationRequest {
        data_root_hex: request.data_root_hex.clone(),
        height: request.height,
        validator_set: request.validator_set.clone(),
        commit: request.commit.clone(),
    })
}
