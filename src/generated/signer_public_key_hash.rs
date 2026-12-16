#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// SignerPublicKeyHash is an XDR Struct defined as:
///
/// ```text
/// struct SignerPublicKeyHash
/// {
///     SignerPublicKeyType type;
///     /* SHA-256 of the XDR encoding of the SignerPublicKey */
///     Hash keyID;
/// };
/// ```
///
#[cfg(feature = "cap_0092_ml_dsa_signatures")]
#[cfg_attr(feature = "alloc", derive(Default))]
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
pub struct SignerPublicKeyHash {
    #[cfg_attr(
        all(feature = "serde", feature = "alloc"),
        serde(rename = "type", alias = "type_")
    )]
    #[cfg_attr(feature = "schemars", schemars(rename = "type"))]
    pub type_: SignerPublicKeyType,
    pub key_id: Hash,
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl ReadXdr for SignerPublicKeyHash {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            Ok(Self {
                type_: SignerPublicKeyType::read_xdr(r)?,
                key_id: Hash::read_xdr(r)?,
            })
        })
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl WriteXdr for SignerPublicKeyHash {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            self.type_.write_xdr(w)?;
            self.key_id.write_xdr(w)?;
            Ok(())
        })
    }
}
