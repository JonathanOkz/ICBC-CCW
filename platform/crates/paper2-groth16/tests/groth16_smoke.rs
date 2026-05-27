use paper2_core::hexutil::decode_b256;
use paper2_core::local_v1::{execute, LocalInputs};
use paper2_core::workload_v1::workload_for_run;
use paper2_groth16::{
    build_bundle, generate_setup, serialize_proof, transcript_commitment, verify_bundle, vk_bytes,
};

#[test]
fn deterministic_setup_and_bundle_roundtrip() -> anyhow::Result<()> {
    let setup_seed =
        decode_b256("0x5a5a0f1e2d3c4b59687766554433221100ffeeddccbbaa998877665544332211")?;
    let (pk_a, vk_a) = generate_setup(setup_seed)?;
    let (pk_b, vk_b) = generate_setup(setup_seed)?;
    assert_eq!(vk_bytes(&vk_a)?, vk_bytes(&vk_b)?);

    let workload = workload_for_run(10, 4, "smoke");
    let inputs = LocalInputs {
        chain_instance_id: 1,
        genesis_root: decode_b256(
            "0x1111111111111111111111111111111111111111111111111111111111111111",
        )?,
        height: 10,
        seed_run: decode_b256(
            "0x2222222222222222222222222222222222222222222222222222222222222222",
        )?,
        params_workload_hash: workload.params_workload_hash()?,
    };
    let execution = execute(&inputs);
    let bounds = paper2_core::artifact_v2::segment_bounds(10, 4)?;
    let transcript =
        paper2_core::artifact_v2::transcript_for_segment(&inputs, &execution, &bounds[0]);

    let vk_hash = paper2_core::attestation_v1::keccak(&vk_bytes(&vk_a)?);
    let bundle = build_bundle(&transcript, &vk_hash, 1, &pk_a)?;
    verify_bundle(&vk_a, &bundle.statement, &bundle.proof)?;

    assert_eq!(
        transcript_commitment(&bundle.statement, &bundle.witness)?,
        bundle.statement.segment_transcript_commitment
    );
    assert_eq!(serialize_proof(&bundle.proof)?.len(), 128);

    let bundle_b = build_bundle(&transcript, &vk_hash, 1, &pk_b)?;
    assert_eq!(
        serialize_proof(&bundle.proof)?,
        serialize_proof(&bundle_b.proof)?
    );

    Ok(())
}
