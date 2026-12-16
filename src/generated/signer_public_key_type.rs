#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// SignerPublicKeyType is an XDR Enum defined as:
///
/// ```text
/// enum SignerPublicKeyType
/// {
///     SIGNER_PUBLIC_KEY_ML_DSA_65 = 0
/// };
/// ```
///
// enum
#[cfg(feature = "cap_0092_ml_dsa_signatures")]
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
pub enum SignerPublicKeyType {
    #[cfg(feature = "cap_0092_ml_dsa_signatures")]
    #[cfg_attr(feature = "alloc", default)]
    SignerPublicKeyMlDsa65 = 0,
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl SignerPublicKeyType {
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
            Self::SignerPublicKeyMlDsa65 => "SignerPublicKeyMlDsa65",
        }
    }

    #[must_use]
    pub const fn variants() -> [SignerPublicKeyType; Self::_VARIANTS.len()] {
        Self::VARIANTS
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Name for SignerPublicKeyType {
    #[must_use]
    fn name(&self) -> &'static str {
        Self::name(self)
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Variants<SignerPublicKeyType> for SignerPublicKeyType {
    fn variants() -> slice::Iter<'static, SignerPublicKeyType> {
        Self::VARIANTS.iter()
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Enum for SignerPublicKeyType {}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl fmt::Display for SignerPublicKeyType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl TryFrom<i32> for SignerPublicKeyType {
    type Error = Error;

    fn try_from(i: i32) -> Result<Self, Error> {
        let e = match i {
            #[cfg(feature = "cap_0092_ml_dsa_signatures")]
            0 => SignerPublicKeyType::SignerPublicKeyMlDsa65,
            #[allow(unreachable_patterns)]
            _ => return Err(Error::Invalid),
        };
        Ok(e)
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl From<SignerPublicKeyType> for i32 {
    #[must_use]
    fn from(e: SignerPublicKeyType) -> Self {
        e as Self
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl ReadXdr for SignerPublicKeyType {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            let e = i32::read_xdr(r)?;
            let v: Self = e.try_into()?;
            Ok(v)
        })
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl WriteXdr for SignerPublicKeyType {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            let i: i32 = (*self).into();
            i.write_xdr(w)
        })
    }
}
