#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// SignerPublicKey is an XDR Union defined as:
///
/// ```text
/// union SignerPublicKey switch (SignerPublicKeyType type)
/// {
/// case SIGNER_PUBLIC_KEY_ML_DSA_65:
///     /* FIPS 204 pkEncode, exactly 1,952 bytes (enforced by core) */
///     opaque mlDsa65<1952>;
/// };
/// ```
///
// union with discriminant SignerPublicKeyType
#[cfg(feature = "cap_0092_ml_dsa_signatures")]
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
pub enum SignerPublicKey {
    #[cfg(feature = "cap_0092_ml_dsa_signatures")]
    SignerPublicKeyMlDsa65(BytesM<1952>),
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
#[cfg(feature = "cap_0092_ml_dsa_signatures")]
#[cfg(feature = "alloc")]
impl Default for SignerPublicKey {
    fn default() -> Self {
        Self::SignerPublicKeyMlDsa65(BytesM::<1952>::default())
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl SignerPublicKey {
    const _VARIANTS: &[SignerPublicKeyType] = &[
        #[cfg(feature = "cap_0092_ml_dsa_signatures")]
        SignerPublicKeyType::SignerPublicKeyMlDsa65,
    ];
    pub const VARIANTS: [SignerPublicKeyType; Self::_VARIANTS.len()] = {
        let mut arr = [Self::_VARIANTS[0]; Self::_VARIANTS.len()];
        let mut i = 1;
        while i < Self::_VARIANTS.len() {
            arr[i] = Self::_VARIANTS[i];
            i += 1;
        }
        arr
    };
    const _VARIANTS_STR: &[&str] = &[
        #[cfg(feature = "cap_0092_ml_dsa_signatures")]
        "SignerPublicKeyMlDsa65",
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
            #[cfg(feature = "cap_0092_ml_dsa_signatures")]
            Self::SignerPublicKeyMlDsa65(_) => "SignerPublicKeyMlDsa65",
        }
    }

    #[must_use]
    pub const fn discriminant(&self) -> SignerPublicKeyType {
        #[allow(clippy::match_same_arms)]
        match self {
            #[cfg(feature = "cap_0092_ml_dsa_signatures")]
            Self::SignerPublicKeyMlDsa65(_) => SignerPublicKeyType::SignerPublicKeyMlDsa65,
        }
    }

    #[must_use]
    pub const fn variants() -> [SignerPublicKeyType; Self::_VARIANTS.len()] {
        Self::VARIANTS
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Name for SignerPublicKey {
    #[must_use]
    fn name(&self) -> &'static str {
        Self::name(self)
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Discriminant<SignerPublicKeyType> for SignerPublicKey {
    #[must_use]
    fn discriminant(&self) -> SignerPublicKeyType {
        Self::discriminant(self)
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Variants<SignerPublicKeyType> for SignerPublicKey {
    fn variants() -> slice::Iter<'static, SignerPublicKeyType> {
        Self::VARIANTS.iter()
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Union<SignerPublicKeyType> for SignerPublicKey {}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl ReadXdr for SignerPublicKey {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            let dv: SignerPublicKeyType = <SignerPublicKeyType as ReadXdr>::read_xdr(r)?;
            #[allow(clippy::match_same_arms, clippy::match_wildcard_for_single_variants)]
            let v = match dv {
                #[cfg(feature = "cap_0092_ml_dsa_signatures")]
                SignerPublicKeyType::SignerPublicKeyMlDsa65 => {
                    Self::SignerPublicKeyMlDsa65(BytesM::<1952>::read_xdr(r)?)
                }
                #[allow(unreachable_patterns)]
                _ => return Err(Error::Invalid),
            };
            Ok(v)
        })
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl WriteXdr for SignerPublicKey {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            self.discriminant().write_xdr(w)?;
            #[allow(clippy::match_same_arms)]
            match self {
                #[cfg(feature = "cap_0092_ml_dsa_signatures")]
                Self::SignerPublicKeyMlDsa65(v) => v.write_xdr(w)?,
            };
            Ok(())
        })
    }
}
