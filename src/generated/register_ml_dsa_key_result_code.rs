#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// RegisterMlDsaKeyResultCode is an XDR Enum defined as:
///
/// ```text
/// enum RegisterMlDsaKeyResultCode
/// {
///     // codes considered as "success" for the operation
///     REGISTER_ML_DSA_KEY_SUCCESS = 0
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
pub enum RegisterMlDsaKeyResultCode {
    #[cfg(feature = "cap_0092_ml_dsa_signatures")]
    #[cfg_attr(feature = "alloc", default)]
    RegisterMlDsaKeySuccess = 0,
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl RegisterMlDsaKeyResultCode {
    const _VARIANTS: &[RegisterMlDsaKeyResultCode] = &[
        #[cfg(feature = "cap_0092_ml_dsa_signatures")]
        RegisterMlDsaKeyResultCode::RegisterMlDsaKeySuccess,
    ];
    pub const VARIANTS: [RegisterMlDsaKeyResultCode; Self::_VARIANTS.len()] = {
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
        "RegisterMlDsaKeySuccess",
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
            Self::RegisterMlDsaKeySuccess => "RegisterMlDsaKeySuccess",
        }
    }

    #[must_use]
    pub const fn variants() -> [RegisterMlDsaKeyResultCode; Self::_VARIANTS.len()] {
        Self::VARIANTS
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Name for RegisterMlDsaKeyResultCode {
    #[must_use]
    fn name(&self) -> &'static str {
        Self::name(self)
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Variants<RegisterMlDsaKeyResultCode> for RegisterMlDsaKeyResultCode {
    fn variants() -> slice::Iter<'static, RegisterMlDsaKeyResultCode> {
        Self::VARIANTS.iter()
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Enum for RegisterMlDsaKeyResultCode {}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl fmt::Display for RegisterMlDsaKeyResultCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl TryFrom<i32> for RegisterMlDsaKeyResultCode {
    type Error = Error;

    fn try_from(i: i32) -> Result<Self, Error> {
        let e = match i {
            #[cfg(feature = "cap_0092_ml_dsa_signatures")]
            0 => RegisterMlDsaKeyResultCode::RegisterMlDsaKeySuccess,
            #[allow(unreachable_patterns)]
            _ => return Err(Error::Invalid),
        };
        Ok(e)
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl From<RegisterMlDsaKeyResultCode> for i32 {
    #[must_use]
    fn from(e: RegisterMlDsaKeyResultCode) -> Self {
        e as Self
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl ReadXdr for RegisterMlDsaKeyResultCode {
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
impl WriteXdr for RegisterMlDsaKeyResultCode {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            let i: i32 = (*self).into();
            i.write_xdr(w)
        })
    }
}
