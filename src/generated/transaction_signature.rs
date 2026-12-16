#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// TransactionSignature is an XDR Union defined as:
///
/// ```text
/// union TransactionSignature switch (TransactionSignatureType type)
/// {
/// case TX_SIGNATURE_LEGACY:
///     DecoratedSignature legacy;
/// case TX_SIGNATURE_ED25519:
///     Ed25519KeyedSignature ed25519;
/// #ifdef CAP_0092_ML_DSA_SIGNATURES
/// case TX_SIGNATURE_ML_DSA_65:
///     MlDsa65Signature mlDsa65;
/// #endif
/// };
/// ```
///
// union with discriminant TransactionSignatureType
#[cfg(feature = "cap_0091_keyed_signatures")]
#[cfg_attr(feature = "serde", cfg_eval::cfg_eval)]
#[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(
    all(feature = "serde", feature = "alloc"),
    serde_with::serde_as,
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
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
#[cfg(feature = "cap_0091_keyed_signatures")]
#[cfg(feature = "alloc")]
impl Default for TransactionSignature {
    fn default() -> Self {
        Self::Legacy(DecoratedSignature::default())
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl TransactionSignature {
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
            Self::Legacy(_) => "Legacy",
            #[cfg(feature = "cap_0091_keyed_signatures")]
            Self::Ed25519(_) => "Ed25519",
            #[cfg(all(
                feature = "cap_0091_keyed_signatures",
                feature = "cap_0092_ml_dsa_signatures"
            ))]
            Self::MlDsa65(_) => "MlDsa65",
        }
    }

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

    #[must_use]
    pub const fn variants() -> [TransactionSignatureType; Self::_VARIANTS.len()] {
        Self::VARIANTS
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl Name for TransactionSignature {
    #[must_use]
    fn name(&self) -> &'static str {
        Self::name(self)
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl Discriminant<TransactionSignatureType> for TransactionSignature {
    #[must_use]
    fn discriminant(&self) -> TransactionSignatureType {
        Self::discriminant(self)
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl Variants<TransactionSignatureType> for TransactionSignature {
    fn variants() -> slice::Iter<'static, TransactionSignatureType> {
        Self::VARIANTS.iter()
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl Union<TransactionSignatureType> for TransactionSignature {}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl ReadXdr for TransactionSignature {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            let dv: TransactionSignatureType = <TransactionSignatureType as ReadXdr>::read_xdr(r)?;
            #[allow(clippy::match_same_arms, clippy::match_wildcard_for_single_variants)]
            let v = match dv {
                #[cfg(feature = "cap_0091_keyed_signatures")]
                TransactionSignatureType::Legacy => Self::Legacy(DecoratedSignature::read_xdr(r)?),
                #[cfg(feature = "cap_0091_keyed_signatures")]
                TransactionSignatureType::Ed25519 => {
                    Self::Ed25519(Ed25519KeyedSignature::read_xdr(r)?)
                }
                #[cfg(all(
                    feature = "cap_0091_keyed_signatures",
                    feature = "cap_0092_ml_dsa_signatures"
                ))]
                TransactionSignatureType::MlDsa65 => Self::MlDsa65(MlDsa65Signature::read_xdr(r)?),
                #[allow(unreachable_patterns)]
                _ => return Err(Error::Invalid),
            };
            Ok(v)
        })
    }
}

#[cfg(feature = "cap_0091_keyed_signatures")]
impl WriteXdr for TransactionSignature {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            self.discriminant().write_xdr(w)?;
            #[allow(clippy::match_same_arms)]
            match self {
                #[cfg(feature = "cap_0091_keyed_signatures")]
                Self::Legacy(v) => v.write_xdr(w)?,
                #[cfg(feature = "cap_0091_keyed_signatures")]
                Self::Ed25519(v) => v.write_xdr(w)?,
                #[cfg(all(
                    feature = "cap_0091_keyed_signatures",
                    feature = "cap_0092_ml_dsa_signatures"
                ))]
                Self::MlDsa65(v) => v.write_xdr(w)?,
            };
            Ok(())
        })
    }
}
