/// A value that breaks a rule of the geography domain.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("`{value}` is not an ISO 3166-1 alpha-2 country code")]
    InvalidCountryCode { value: String },

    #[error("a city needs a name")]
    UnnamedCity,
}
