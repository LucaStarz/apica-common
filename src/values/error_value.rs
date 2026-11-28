#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ErrorValue {
    pub name: Option<String>,
    pub details: Option<String>,
    pub stack_trace: Vec<String>,
}

impl ErrorValue {
    pub fn new(name: impl Into<String>, details: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            details: Some(details.into()),
            stack_trace: Vec::new(),
        }
    }

    pub fn empty_null() -> Self {
        Self::default()
    }
}