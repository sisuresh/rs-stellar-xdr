#![cfg(feature = "alloc")]

use crate::{Hash, TransactionEnvelope};

#[test]
fn default() {
    let v = Hash::default();
    assert_eq!(v, Hash([0; 32]));

    let v = TransactionEnvelope::default();
    assert!(matches!(v, TransactionEnvelope::Tx(_)));
}

#[cfg(feature = "cap_0091_keyed_signatures")]
#[test]
fn default_ed25519_keyed_signature() {
    let v = crate::Ed25519KeyedSignature::default();
    assert_eq!(v.ed25519, crate::Uint256([0; 32]));
    assert_eq!(v.signature, [0; 64]);
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
#[test]
fn default_ml_dsa_large_arrays() {
    assert_eq!(crate::MlDsaKeyEntry::default().public_key, [0; 1952]);
    assert_eq!(crate::RegisterMlDsaKeyOp::default().public_key, [0; 1952]);
    #[cfg(feature = "cap_0091_keyed_signatures")]
    assert_eq!(crate::MlDsa65Signature::default().signature, [0; 3309]);
}
