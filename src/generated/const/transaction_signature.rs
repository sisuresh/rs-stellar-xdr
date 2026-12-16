#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// TransactionSignature is a borrowing equivalent of [`TransactionSignature`](super::super::TransactionSignature)
/// over `'static` data, for const XDR encoding.
#[cfg(feature = "cap_0091_keyed_signatures")]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[allow(clippy::large_enum_variant)]
pub enum TransactionSignature {
    #[cfg(feature = "cap_0091_keyed_signatures")]
    Legacy(DecoratedSignature),
    #[cfg(feature = "cap_0091_keyed_signatures")]
    Ed25519(Ed25519KeyedSignature),
    #[cfg(all(
        feature = "cap_0091_keyed_signatures",
        feature = "cap_0092_ml_dsa_signatures"
    ))]
    MlDsa65(MlDsa65Signature),
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl TransactionSignature {
    #[must_use]
    pub const fn discriminant(&self) -> TransactionSignatureType {
        #[allow(clippy::match_same_arms)]
        match self {
            #[cfg(feature = "cap_0091_keyed_signatures")]
            Self::Legacy(_) => TransactionSignatureType::Legacy,
            #[cfg(feature = "cap_0091_keyed_signatures")]
            Self::Ed25519(_) => TransactionSignatureType::Ed25519,
            #[cfg(all(
                feature = "cap_0091_keyed_signatures",
                feature = "cap_0092_ml_dsa_signatures"
            ))]
            Self::MlDsa65(_) => TransactionSignatureType::MlDsa65,
        }
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl TransactionSignature {
    /// The exact XDR-encoded length of this value, in bytes.
    ///
    /// Evaluable in a const context, so a caller (such as a proc-macro) can
    /// size a buffer for [`Self::const_to_xdr`] at compile time.
    #[must_use]
    pub const fn const_xdr_len(&self) -> usize {
        let mut empty: [u8; 0] = [];
        let mut w = ConstWriter::new(&mut empty);
        w.write_type_transaction_signature(self);
        w.len()
    }

    /// Serialize this value as XDR into a fixed-size `[u8; N]` using only const
    /// operations. This is the const counterpart to
    /// [`WriteXdr::to_xdr`](super::super::WriteXdr::to_xdr).
    ///
    /// `N` must equal [`Self::const_xdr_len`]. It is intended for callers, such
    /// as a proc-macro, that compute the length with `const_xdr_len` and pass
    /// it as `N`; `const_to_xdr` itself does not need to call `const_xdr_len`.
    ///
    /// # Panics
    ///
    /// Panics if `N` does not equal the value's [`Self::const_xdr_len`].
    #[must_use]
    pub const fn const_to_xdr<const N: usize>(&self) -> [u8; N] {
        let mut buf = [0u8; N];
        let mut w = ConstWriter::new(&mut buf);
        w.write_type_transaction_signature(self);
        assert!(
            w.len() == N,
            "const_to_xdr: N does not equal the XDR-encoded length"
        );
        buf
    }
}

impl ConstWriter<'_> {
    #[cfg(feature = "cap_0091_keyed_signatures")]
    /// Serializes a [`TransactionSignature`], mirroring `<TransactionSignature as WriteXdr>::write_xdr`.
    pub const fn write_type_transaction_signature(&mut self, v: &TransactionSignature) {
        let d = v.discriminant();
        self.write_type_transaction_signature_type(&d);
        #[allow(clippy::match_same_arms)]
        match v {
            #[cfg(feature = "cap_0091_keyed_signatures")]
            TransactionSignature::Legacy(value) => {
                self.write_type_decorated_signature(value);
            }
            #[cfg(feature = "cap_0091_keyed_signatures")]
            TransactionSignature::Ed25519(value) => {
                self.write_type_ed25519_keyed_signature(value);
            }
            #[cfg(all(
                feature = "cap_0091_keyed_signatures",
                feature = "cap_0092_ml_dsa_signatures"
            ))]
            TransactionSignature::MlDsa65(value) => {
                self.write_type_ml_dsa65_signature(value);
            }
        }
    }

    #[cfg(feature = "cap_0091_keyed_signatures")]
    /// Serializes a variable-length array of [`TransactionSignature`], mirroring `<VecM<TransactionSignature, MAX> as WriteXdr>::write_xdr`.
    pub const fn write_type_vec_transaction_signature<const MAX: u32>(
        &mut self,
        v: &VecM<TransactionSignature, MAX>,
    ) {
        let s = v.as_slice();
        let len = s.len();
        self.write_len(len);
        let mut i = 0usize;
        while i < len {
            self.write_type_transaction_signature(&s[i]);
            i += 1;
        }
    }
}
