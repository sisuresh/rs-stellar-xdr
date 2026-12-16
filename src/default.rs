//# Custom default implementations of some types.
#![cfg(feature = "alloc")]

use super::{TransactionEnvelope, TransactionV1Envelope};

impl Default for TransactionEnvelope {
    fn default() -> Self {
        Self::Tx(TransactionV1Envelope::default())
    }
}

// `Default` is not derivable for a `[u8; 64]` field.
#[cfg(feature = "cap_0091_keyed_signatures")]
impl Default for super::Ed25519KeyedSignature {
    fn default() -> Self {
        Self {
            ed25519: super::Uint256::default(),
            signature: [0; 64],
        }
    }
}
