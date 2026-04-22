use anyhow::Result;

use crate::{client::CelestiaClient, PreparedVerificationRequest, SignatureVerificationState};

pub mod tiles;

pub fn run(
    request: &PreparedVerificationRequest,
    client: &CelestiaClient,
) -> Result<SignatureVerificationState> {
    tiles::run_serial_signature_verification(request, client)
}
