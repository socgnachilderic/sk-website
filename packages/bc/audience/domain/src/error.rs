/// An audience value rejected because it breaks a domain invariant.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("`{0}` is not the path of a page: `/` then lowercase words, digits and dashes")]
    PagePath(String),
}
