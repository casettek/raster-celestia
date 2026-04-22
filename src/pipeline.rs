use anyhow::Result;

use crate::{
    client::CelestiaClient, consensus_finalize, request_prepare, verify_signatures,
    CelestiaClientSpec, ConsensusVerificationRequest, ConsensusVerificationState,
};

pub fn run(
    request: &ConsensusVerificationRequest,
    client_spec: &CelestiaClientSpec,
) -> Result<ConsensusVerificationState> {
    let client = CelestiaClient::new(client_spec.clone());
    let prepared_request = request_prepare::run(request)?;
    let signature_verification = verify_signatures::run(&prepared_request, &client)?;
    let consensus_finalize = consensus_finalize::run(&prepared_request, &signature_verification)?;

    Ok(ConsensusVerificationState {
        request_prepare: prepared_request,
        signature_verification,
        consensus_finalize,
    })
}
