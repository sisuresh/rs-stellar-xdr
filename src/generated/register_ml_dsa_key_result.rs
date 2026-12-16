#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// RegisterMlDsaKeyResult is an XDR Union defined as:
///
/// ```text
/// union RegisterMlDsaKeyResult switch (RegisterMlDsaKeyResultCode code)
/// {
/// case REGISTER_ML_DSA_KEY_SUCCESS:
///     void;
/// };
/// ```
///
// union with discriminant RegisterMlDsaKeyResultCode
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
pub enum RegisterMlDsaKeyResult {
    #[cfg(feature = "cap_0092_ml_dsa_signatures")]
    RegisterMlDsaKeySuccess,
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
#[cfg(feature = "cap_0092_ml_dsa_signatures")]
#[cfg(feature = "alloc")]
impl Default for RegisterMlDsaKeyResult {
    fn default() -> Self {
        Self::RegisterMlDsaKeySuccess
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl RegisterMlDsaKeyResult {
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
    pub const fn discriminant(&self) -> RegisterMlDsaKeyResultCode {
        #[allow(clippy::match_same_arms)]
        match self {
            #[cfg(feature = "cap_0092_ml_dsa_signatures")]
            Self::RegisterMlDsaKeySuccess => RegisterMlDsaKeyResultCode::RegisterMlDsaKeySuccess,
        }
    }

    #[must_use]
    pub const fn variants() -> [RegisterMlDsaKeyResultCode; Self::_VARIANTS.len()] {
        Self::VARIANTS
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Name for RegisterMlDsaKeyResult {
    #[must_use]
    fn name(&self) -> &'static str {
        Self::name(self)
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Discriminant<RegisterMlDsaKeyResultCode> for RegisterMlDsaKeyResult {
    #[must_use]
    fn discriminant(&self) -> RegisterMlDsaKeyResultCode {
        Self::discriminant(self)
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Variants<RegisterMlDsaKeyResultCode> for RegisterMlDsaKeyResult {
    fn variants() -> slice::Iter<'static, RegisterMlDsaKeyResultCode> {
        Self::VARIANTS.iter()
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl Union<RegisterMlDsaKeyResultCode> for RegisterMlDsaKeyResult {}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl ReadXdr for RegisterMlDsaKeyResult {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            let dv: RegisterMlDsaKeyResultCode =
                <RegisterMlDsaKeyResultCode as ReadXdr>::read_xdr(r)?;
            #[allow(clippy::match_same_arms, clippy::match_wildcard_for_single_variants)]
            let v = match dv {
                #[cfg(feature = "cap_0092_ml_dsa_signatures")]
                RegisterMlDsaKeyResultCode::RegisterMlDsaKeySuccess => {
                    Self::RegisterMlDsaKeySuccess
                }
                #[allow(unreachable_patterns)]
                _ => return Err(Error::Invalid),
            };
            Ok(v)
        })
    }
}

#[cfg(feature = "cap_0092_ml_dsa_signatures")]
impl WriteXdr for RegisterMlDsaKeyResult {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| {
            self.discriminant().write_xdr(w)?;
            #[allow(clippy::match_same_arms)]
            match self {
                #[cfg(feature = "cap_0092_ml_dsa_signatures")]
                Self::RegisterMlDsaKeySuccess => ().write_xdr(w)?,
            };
            Ok(())
        })
    }
}
