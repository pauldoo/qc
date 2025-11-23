use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum QcError {
    #[error("State not normalized")]
    NotNormalized()
}
