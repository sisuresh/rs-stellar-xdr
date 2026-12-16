#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// MlDsaKeyEntry is an XDR Struct defined as:
///
/// ```text
/// struct MlDsaKeyEntry
/// {
///     Hash keyID;             // SHA-256 of publicKey
///     opaque publicKey[1952]; // FIPS 204 pkEncode, ML-DSA-65
///     union switch (int v)
///     {
///     case 0:
///         void;
///     }
///     ext;
/// };
/// ```
///
#[cfg(feature = "cap_0092_ml_dsa_signatures")]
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
pub struct MlDsaKeyEntry {
    pub key_id: Hash,
    #[cfg_attr(all(feature = "serde", feature = "alloc"), serde_as(as = "ArrayOrHex"))]
    pub public_key: [u8; 1952],
    pub ext: MlDsaKeyEntryExt,
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl ReadXdr for MlDsaKeyEntry {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            Ok(Self {
                key_id: Hash::read_xdr(r)?,
                public_key: <[u8; 1952]>::read_xdr(r)?,
                ext: MlDsaKeyEntryExt::read_xdr(r)?,
            })
        })
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl WriteXdr for MlDsaKeyEntry {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            self.key_id.write_xdr(w)?;
            self.public_key.write_xdr(w)?;
            self.ext.write_xdr(w)?;
            Ok(())
        })
    }
}
