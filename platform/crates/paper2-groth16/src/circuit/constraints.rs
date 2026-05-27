use super::poseidon::poseidon_config;
use super::transcript::bytes32_to_fr;
use super::types::{SegmentStatement, SegmentWitness, MAX_STEPS};
use anyhow::Result;
use ark_bn254::Fr;
use ark_crypto_primitives::sponge::constraints::CryptographicSpongeVar;
use ark_crypto_primitives::sponge::poseidon::constraints::PoseidonSpongeVar;
use ark_r1cs_std::alloc::AllocVar;
use ark_r1cs_std::eq::EqGadget;
use ark_r1cs_std::fields::fp::FpVar;
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};

#[derive(Clone)]
pub(crate) struct SegmentCircuit {
    pub(crate) statement: SegmentStatement,
    pub(crate) witness: SegmentWitness,
}

impl SegmentCircuit {
    pub(crate) fn padded_empty() -> Self {
        let zero = [0u8; 32];
        Self {
            statement: SegmentStatement {
                chain_instance_id: 0,
                segment_index: 0,
                start_height: 0,
                end_height: 2,
                step_count: 2,
                start_root: zero,
                end_root: zero,
                segment_transcript_commitment: zero,
                vk_hash: zero,
                circuit_id: 0,
            },
            witness: SegmentWitness {
                step_prev_roots: [zero; MAX_STEPS],
                step_msgs: [zero; MAX_STEPS],
                step_next_roots: [zero; MAX_STEPS],
            },
        }
    }
}

impl ConstraintSynthesizer<Fr> for SegmentCircuit {
    fn generate_constraints(self, cs: ConstraintSystemRef<Fr>) -> Result<(), SynthesisError> {
        let params = poseidon_config();

        let chain_instance_id = FpVar::<Fr>::new_input(cs.clone(), || {
            Ok(Fr::from(self.statement.chain_instance_id))
        })?;
        let segment_index =
            FpVar::<Fr>::new_input(cs.clone(), || Ok(Fr::from(self.statement.segment_index)))?;
        let start_height =
            FpVar::<Fr>::new_input(cs.clone(), || Ok(Fr::from(self.statement.start_height)))?;
        let end_height =
            FpVar::<Fr>::new_input(cs.clone(), || Ok(Fr::from(self.statement.end_height)))?;
        let step_count =
            FpVar::<Fr>::new_input(cs.clone(), || Ok(Fr::from(self.statement.step_count)))?;
        let start_root =
            FpVar::<Fr>::new_input(cs.clone(), || Ok(bytes32_to_fr(&self.statement.start_root)))?;
        let end_root =
            FpVar::<Fr>::new_input(cs.clone(), || Ok(bytes32_to_fr(&self.statement.end_root)))?;
        let commitment = FpVar::<Fr>::new_input(cs.clone(), || {
            Ok(bytes32_to_fr(&self.statement.segment_transcript_commitment))
        })?;
        let vk_hash =
            FpVar::<Fr>::new_input(cs.clone(), || Ok(bytes32_to_fr(&self.statement.vk_hash)))?;
        let circuit_id =
            FpVar::<Fr>::new_input(cs.clone(), || Ok(Fr::from(self.statement.circuit_id)))?;

        let mut prev_roots = Vec::with_capacity(MAX_STEPS);
        let mut step_msgs = Vec::with_capacity(MAX_STEPS);
        let mut next_roots = Vec::with_capacity(MAX_STEPS);
        for index in 0..MAX_STEPS {
            prev_roots.push(FpVar::<Fr>::new_witness(cs.clone(), || {
                Ok(bytes32_to_fr(&self.witness.step_prev_roots[index]))
            })?);
            step_msgs.push(FpVar::<Fr>::new_witness(cs.clone(), || {
                Ok(bytes32_to_fr(&self.witness.step_msgs[index]))
            })?);
            next_roots.push(FpVar::<Fr>::new_witness(cs.clone(), || {
                Ok(bytes32_to_fr(&self.witness.step_next_roots[index]))
            })?);
        }

        let two = FpVar::<Fr>::Constant(Fr::from(2u64));
        let three = FpVar::<Fr>::Constant(Fr::from(3u64));
        let zero = FpVar::<Fr>::Constant(Fr::from(0u64));
        let one = FpVar::<Fr>::Constant(Fr::from(1u64));

        ((step_count.clone() - two.clone()) * (step_count.clone() - three.clone()))
            .enforce_equal(&zero)?;
        let is_three = step_count.clone() - two.clone();
        (is_three.clone() * (is_three.clone() - one.clone())).enforce_equal(&zero)?;
        (start_height.clone() + step_count.clone()).enforce_equal(&end_height)?;

        prev_roots[0].enforce_equal(&start_root)?;
        next_roots[0].enforce_equal(&prev_roots[1])?;

        let bridge_expected =
            end_root.clone() + is_three.clone() * (prev_roots[2].clone() - end_root.clone());
        next_roots[1].enforce_equal(&bridge_expected)?;
        next_roots[2].enforce_equal(&(is_three.clone() * end_root.clone()))?;

        (prev_roots[2].clone() * (one.clone() - is_three.clone())).enforce_equal(&zero)?;
        (step_msgs[2].clone() * (one.clone() - is_three.clone())).enforce_equal(&zero)?;
        (next_roots[2].clone() * (one.clone() - is_three.clone())).enforce_equal(&zero)?;

        let mut sponge = PoseidonSpongeVar::<Fr>::new(cs, &params);
        let absorb_vars = vec![
            chain_instance_id.clone(),
            segment_index,
            start_height,
            end_height,
            step_count,
            start_root.clone(),
            end_root.clone(),
            prev_roots[0].clone(),
            step_msgs[0].clone(),
            next_roots[0].clone(),
            prev_roots[1].clone(),
            step_msgs[1].clone(),
            next_roots[1].clone(),
            prev_roots[2].clone(),
            step_msgs[2].clone(),
            next_roots[2].clone(),
            vk_hash,
            circuit_id,
        ];
        sponge.absorb(&absorb_vars)?;
        let output = sponge.squeeze_field_elements(1)?[0].clone();
        output.enforce_equal(&commitment)?;

        Ok(())
    }
}
