use std::{env, path::PathBuf, process};

use raster_celestia::{
    load_json_from_path, run_consensus_verification, CelestiaClientSpec, CommitBundle,
    ConsensusVerificationRequest, ValidatorSet,
};

fn print_usage() {
    eprintln!(
        "Usage: raster-celestia <rpc-url> <validator-set.json> <commit.json> <data-root-hex>"
    );
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error:#}");
        process::exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    if args.len() != 5 {
        print_usage();
        process::exit(1);
    }

    let rpc_url = args[1].clone();
    let validator_set_path = PathBuf::from(&args[2]);
    let commit_path = PathBuf::from(&args[3]);
    let data_root_hex = args[4].clone();

    let client = CelestiaClientSpec {
        rpc_url,
        network_id: None,
    };
    let validator_set: ValidatorSet = load_json_from_path(&validator_set_path)?;
    let commit: CommitBundle = load_json_from_path(&commit_path)?;
    let request = ConsensusVerificationRequest {
        data_root_hex,
        height: None,
        validator_set,
        commit,
    };

    let verification_state = run_consensus_verification(&request, &client)?;
    println!("{}", serde_json::to_string_pretty(&verification_state)?);

    Ok(())
}
