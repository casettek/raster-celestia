use anyhow::{bail, Result};

use crate::{ConsensusVerificationResult, PreparedVerificationRequest, SignatureVerificationState};

pub fn run(
    _request: &PreparedVerificationRequest,
    _signature_verification: &SignatureVerificationState,
) -> Result<ConsensusVerificationResult> {
    bail!("consensus finalization is not implemented yet")
}
