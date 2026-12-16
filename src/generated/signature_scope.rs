#[allow(unused_imports, clippy::wildcard_imports)]
use super::*;

/// SignatureScope is an XDR Typedef defined as:
///
/// ```text
/// typedef opaque SignatureScope[16];
/// ```
///
#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
#[cfg_attr(feature = "serde", cfg_eval::cfg_eval)]
#[cfg_attr(feature = "alloc", derive(Default))]
#[derive(Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "arbitrary", derive(Arbitrary))]
#[cfg_attr(
    all(feature = "serde", feature = "alloc"),
    derive(serde_with::SerializeDisplay, serde_with::DeserializeFromStr)
)]
pub struct SignatureScope(pub [u8; 16]);

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl core::fmt::Debug for SignatureScope {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let v = &self.0;
        write!(f, "SignatureScope(")?;
        for b in v {
            write!(f, "{b:02x}")?;
        }
        write!(f, ")")?;
        Ok(())
    }
}
#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl core::fmt::Display for SignatureScope {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let v = &self.0;
        for b in v {
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
#[cfg(feature = "alloc")]
impl core::str::FromStr for SignatureScope {
    type Err = Error;
    fn from_str(s: &str) -> core::result::Result<Self, Self::Err> {
        hex::decode(s).map_err(|_| Error::InvalidHex)?.try_into()
    }
}
#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
#[cfg(feature = "schemars")]
impl schemars::JsonSchema for SignatureScope {
    fn schema_name() -> String {
        "SignatureScope".to_string()
    }

    fn is_referenceable() -> bool {
        false
    }

    fn json_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
        let schema = String::json_schema(gen);
        if let schemars::schema::Schema::Object(mut schema) = schema {
            schema.extensions.insert(
                "contentEncoding".to_owned(),
                serde_json::Value::String("hex".to_string()),
            );
            schema.extensions.insert(
                "contentMediaType".to_owned(),
                serde_json::Value::String("application/binary".to_string()),
            );
            let string = *schema.string.unwrap_or_default().clone();
            schema.string = Some(Box::new(schemars::schema::StringValidation {
                max_length: u32::checked_mul(16, 2).map(Some).unwrap_or_default(),
                min_length: u32::checked_mul(16, 2).map(Some).unwrap_or_default(),
                ..string
            }));
            schema.into()
        } else {
            schema
        }
    }
}
#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl From<SignatureScope> for [u8; 16] {
    #[must_use]
    fn from(x: SignatureScope) -> Self {
        x.0
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl From<[u8; 16]> for SignatureScope {
    #[must_use]
    fn from(x: [u8; 16]) -> Self {
        SignatureScope(x)
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl AsRef<[u8; 16]> for SignatureScope {
    #[must_use]
    fn as_ref(&self) -> &[u8; 16] {
        &self.0
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl ReadXdr for SignatureScope {
    #[cfg(feature = "std")]
    fn read_xdr<R: Read>(r: &mut Limited<R>) -> Result<Self, Error> {
        r.with_limited_depth(|r| {
            let i = <[u8; 16]>::read_xdr(r)?;
            let v = SignatureScope(i);
            Ok(v)
        })
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl WriteXdr for SignatureScope {
    #[cfg(feature = "std")]
    fn write_xdr<W: Write>(&self, w: &mut Limited<W>) -> Result<(), Error> {
        w.with_limited_depth(|w| self.0.write_xdr(w))
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl SignatureScope {
    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
#[cfg(feature = "alloc")]
impl TryFrom<Vec<u8>> for SignatureScope {
    type Error = Error;
    fn try_from(x: Vec<u8>) -> Result<Self, Error> {
        x.as_slice().try_into()
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
#[cfg(feature = "alloc")]
impl TryFrom<&Vec<u8>> for SignatureScope {
    type Error = Error;
    fn try_from(x: &Vec<u8>) -> Result<Self, Error> {
        x.as_slice().try_into()
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl TryFrom<&[u8]> for SignatureScope {
    type Error = Error;
    fn try_from(x: &[u8]) -> Result<Self, Error> {
        Ok(SignatureScope(x.try_into()?))
    }
}

#[cfg(all(
    feature = "cap_0091_keyed_signatures",
    feature = "cap_0092_ml_dsa_signatures"
))]
impl AsRef<[u8]> for SignatureScope {
    #[must_use]
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}
