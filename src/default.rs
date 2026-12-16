//# Custom default implementations of some types.
#![cfg(feature = "alloc")]

use super::{TransactionEnvelope, TransactionV1Envelope};

impl Default for TransactionEnvelope {
    fn default() -> Self {
        Self::Tx(TransactionV1Envelope::default())
    }
}

// `Default` is not derivable for arrays longer than 32.
#[cfg(feature = "cap_0091_keyed_signatures")]
impl Default for super::Ed25519KeyedSignature {
    fn default() -> Self {
        Self {
            ed25519: super::Uint256::default(),
            scope: super::SignatureScope::default(),
            signature: [0; 64],
        }
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl Default for super::MlDsa65Signature {
    fn default() -> Self {
        Self {
            key_id: super::Hash::default(),
            scope: super::SignatureScope::default(),
            signature: [0; 3309],
        }
    }
}
