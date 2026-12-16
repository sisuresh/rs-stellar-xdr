#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// Ed25519KeyedSignature is an XDR Struct defined as:
///
/// ```text
/// struct Ed25519KeyedSignature
/// {
///     uint256 ed25519; // full public key of the signer
///     SignatureScope scope;
///     opaque signature[64];
/// };
/// ```
///
#[cfg(feature = "cap_0091_keyed_signatures")]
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
pub struct Ed25519KeyedSignature {
    pub ed25519: Uint256,
    pub scope: SignatureScope,
    #[cfg_attr(all(feature = "serde", feature = "alloc"), serde_as(as = "ArrayOrHex"))]
    pub signature: [u8; 64],
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl ReadXdr for Ed25519KeyedSignature {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            Ok(Self {
                ed25519: Uint256::read_xdr(r)?,
                scope: SignatureScope::read_xdr(r)?,
                signature: <[u8; 64]>::read_xdr(r)?,
            })
        })
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl WriteXdr for Ed25519KeyedSignature {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            self.ed25519.write_xdr(w)?;
            self.scope.write_xdr(w)?;
            self.signature.write_xdr(w)?;
            Ok(())
        })
    }
}
