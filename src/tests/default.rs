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
