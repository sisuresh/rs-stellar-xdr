#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// SignerPublicKeyEntry is an XDR Struct defined as:
///
/// ```text
/// struct SignerPublicKeyEntry
/// {
///     AccountID accountID;
///     Hash keyID; // key ID of publicKey
///     SignerPublicKey publicKey;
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
pub struct SignerPublicKeyEntry {
    pub account_id: AccountId,
    pub key_id: Hash,
    pub public_key: SignerPublicKey,
    pub ext: SignerPublicKeyEntryExt,
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl ReadXdr for SignerPublicKeyEntry {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            Ok(Self {
                account_id: AccountId::read_xdr(r)?,
                key_id: Hash::read_xdr(r)?,
                public_key: SignerPublicKey::read_xdr(r)?,
                ext: SignerPublicKeyEntryExt::read_xdr(r)?,
            })
        })
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl WriteXdr for SignerPublicKeyEntry {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            self.account_id.write_xdr(w)?;
            self.key_id.write_xdr(w)?;
            self.public_key.write_xdr(w)?;
            self.ext.write_xdr(w)?;
            Ok(())
        })
    }
}
