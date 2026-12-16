#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// RegisterMlDsaKeyOp is an XDR Struct defined as:
///
/// ```text
/// struct RegisterMlDsaKeyOp
/// {
///     opaque publicKey[1952];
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
pub struct RegisterMlDsaKeyOp {
    #[cfg_attr(all(feature = "serde", feature = "alloc"), serde_as(as = "ArrayOrHex"))]
    pub public_key: [u8; 1952],
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl ReadXdr for RegisterMlDsaKeyOp {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            Ok(Self {
                public_key: <[u8; 1952]>::read_xdr(r)?,
            })
        })
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl WriteXdr for RegisterMlDsaKeyOp {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            self.public_key.write_xdr(w)?;
            Ok(())
        })
    }
}
