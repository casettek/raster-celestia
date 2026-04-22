use anyhow::{bail, Result};

use crate::{CelestiaClientSpec, CommitBundle, ValidatorSet};

#[derive(Debug, Clone)]
pub struct CelestiaClient {
    spec: CelestiaClientSpec,
}

impl CelestiaClient {
    pub fn new(spec: CelestiaClientSpec) -> Self {
        Self { spec }
    }

    pub fn spec(&self) -> &CelestiaClientSpec {
        &self.spec
    }

    pub fn fetch_validator_set(&self, _height: Option<u64>) -> Result<ValidatorSet> {
        bail!("Celestia validator-set fetch is not implemented yet")
    }

    pub fn fetch_commit(&self, _height: u64) -> Result<CommitBundle> {
        bail!("Celestia commit fetch is not implemented yet")
    }
}
