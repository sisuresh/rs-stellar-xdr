#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// MlDsa65Signature is an XDR Struct defined as:
///
/// ```text
/// struct MlDsa65Signature
/// {
///     Hash keyID; // key ID of the signer's SignerPublicKey
///     SignatureScope scope;
///     opaque signature[3309];
/// };
/// ```
///
#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", cfg_eval::cfg_eval)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(
    all(feature = "serde", feature = "alloc"),
    serde_with::serde_as,
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct MlDsa65Signature {
    pub key_id: Hash,
    pub scope: SignatureScope,
    #[cfg_attr(all(feature = "serde", feature = "alloc"), serde_as(as = "ArrayOrHex"))]
    pub signature: [u8; 3309],
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl ReadXdr for MlDsa65Signature {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            Ok(Self {
                key_id: Hash::read_xdr(r)?,
                scope: SignatureScope::read_xdr(r)?,
                signature: <[u8; 3309]>::read_xdr(r)?,
            })
        })
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl WriteXdr for MlDsa65Signature {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            self.key_id.write_xdr(w)?;
            self.scope.write_xdr(w)?;
            self.signature.write_xdr(w)?;
            Ok(())
        })
    }
}
