#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// TransactionSignatureType is an XDR Enum defined as:
///
/// ```text
/// enum TransactionSignatureType
/// {
///     TX_SIGNATURE_LEGACY = 0,
///     TX_SIGNATURE_ED25519 = 1
/// #ifdef CAP_0092_ML_DSA_SIGNATURES
///     ,
///     TX_SIGNATURE_ML_DSA_65 = 2
/// #endif
/// };
/// ```
///
// enum
#[cfg(feature = "cap_0091_keyed_signatures")]
#[cfg_attr(feature = "alloc", derive(Default))]
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(
    all(feature = "serde", feature = "alloc"),
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[repr(i32)]
pub enum TransactionSignatureType {
    #[cfg(feature = "cap_0091_keyed_signatures")]
    #[cfg_attr(feature = "alloc", default)]
    Legacy = 0,
    #[cfg(feature = "cap_0091_keyed_signatures")]
    Ed25519 = 1,
    #[cfg(all(
        feature = "cap_0091_keyed_signatures",
        feature = "cap_0092_ml_dsa_signatures"
    ))]
    MlDsa65 = 2,
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl TransactionSignatureType {
    const _VARIANTS: &[TransactionSignatureType] = &[
        #[cfg(feature = "cap_0091_keyed_signatures")]
        TransactionSignatureType::Legacy,
        #[cfg(feature = "cap_0091_keyed_signatures")]
        TransactionSignatureType::Ed25519,
        #[cfg(all(
            feature = "cap_0091_keyed_signatures",
            feature = "cap_0092_ml_dsa_signatures"
        ))]
        TransactionSignatureType::MlDsa65,
    ];
    pub const VARIANTS: [TransactionSignatureType; Self::_VARIANTS.len()] = {
        let mut arr = [Self::_VARIANTS[0]; Self::_VARIANTS.len()];
        let mut i = 1;
        while i < Self::_VARIANTS.len() {
            arr[i] = Self::_VARIANTS[i];
            i += 1;
        }
        arr
    };
    const _VARIANTS_STR: &[&str] = &[
        #[cfg(feature = "cap_0091_keyed_signatures")]
        "Legacy",
        #[cfg(feature = "cap_0091_keyed_signatures")]
        "Ed25519",
        #[cfg(all(
            feature = "cap_0091_keyed_signatures",
            feature = "cap_0092_ml_dsa_signatures"
        ))]
        "MlDsa65",
    ];
    pub const VARIANTS_STR: [&'static str; Self::_VARIANTS_STR.len()] = {
        let mut arr = [Self::_VARIANTS_STR[0]; Self::_VARIANTS_STR.len()];
        let mut i = 1;
        while i < Self::_VARIANTS_STR.len() {
            arr[i] = Self::_VARIANTS_STR[i];
            i += 1;
        }
        arr
    };

    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            #[cfg(feature = "cap_0091_keyed_signatures")]
            Self::Legacy => "Legacy",
            #[cfg(feature = "cap_0091_keyed_signatures")]
            Self::Ed25519 => "Ed25519",
            #[cfg(all(
                feature = "cap_0091_keyed_signatures",
                feature = "cap_0092_ml_dsa_signatures"
            ))]
            Self::MlDsa65 => "MlDsa65",
        }
    }

    #[must_use]
    pub const fn variants() -> [TransactionSignatureType; Self::_VARIANTS.len()] {
        Self::VARIANTS
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl Name for TransactionSignatureType {
    #[must_use]
    fn name(&self) -> &'static str {
        Self::name(self)
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl Variants<TransactionSignatureType> for TransactionSignatureType {
    fn variants() -> slice::Iter<'static, TransactionSignatureType> {
        Self::VARIANTS.iter()
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl Enum for TransactionSignatureType {}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl fmt::Display for TransactionSignatureType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl TryFrom<i32> for TransactionSignatureType {
    type Error = Error;

    fn try_from(i: i32) -> Result<Self, Error> {
        let e = match i {
            #[cfg(feature = "cap_0091_keyed_signatures")]
            0 => TransactionSignatureType::Legacy,
            #[cfg(feature = "cap_0091_keyed_signatures")]
            1 => TransactionSignatureType::Ed25519,
            #[cfg(all(
                feature = "cap_0091_keyed_signatures",
                feature = "cap_0092_ml_dsa_signatures"
            ))]
            2 => TransactionSignatureType::MlDsa65,
            #[allow(unreachable_patterns)]
            _ => return Err(Error::Invalid),
        };
        Ok(e)
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl From<TransactionSignatureType> for i32 {
    #[must_use]
    fn from(e: TransactionSignatureType) -> Self {
        e as Self
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl ReadXdr for TransactionSignatureType {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            let e = i32::read_xdr(r)?;
            let v: Self = e.try_into()?;
            Ok(v)
        })
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl WriteXdr for TransactionSignatureType {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            let i: i32 = (*self).into();
            i.write_xdr(w)
        })
    }
}
