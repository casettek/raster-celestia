use anyhow::{bail, Result};

use crate::{client::CelestiaClient, PreparedVerificationRequest, SignatureVerificationState};

pub fn run_serial_signature_verification(
    _request: &PreparedVerificationRequest,
    _client: &CelestiaClient,
) -> Result<SignatureVerificationState> {
    bail!("serial signature verification tiles are not implemented yet")
}
