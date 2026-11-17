#[derive(Debug)]
pub enum OperationError {
    InternalError
}

impl std::error::Error for OperationError {}
impl std::fmt::Display for OperationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InternalError => {
                write!(f, 
                    "Something goes wrong...\n\
                    report the issue at: \
                    https://github.com/CinisBorn/hero-journey"
                )
            }
        }
    }
}