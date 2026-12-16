#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// HashIdPreimageScopedTxSignature is an XDR NestedStruct defined as:
///
/// ```text
/// struct
///     {
///         Hash networkID;
///         Hash txHash;
///         SignatureScope scope;
///     }
/// ```
///
#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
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
pub struct HashIdPreimageScopedTxSignature {
    pub network_id: Hash,
    pub tx_hash: Hash,
    pub scope: SignatureScope,
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl ReadXdr for HashIdPreimageScopedTxSignature {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            Ok(Self {
                network_id: Hash::read_xdr(r)?,
                tx_hash: Hash::read_xdr(r)?,
                scope: SignatureScope::read_xdr(r)?,
            })
        })
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl WriteXdr for HashIdPreimageScopedTxSignature {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            self.network_id.write_xdr(w)?;
            self.tx_hash.write_xdr(w)?;
            self.scope.write_xdr(w)?;
            Ok(())
        })
    }
}
