use crate::values::TypeValue;

/// A function used as a value: a user function or a lambda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionValue {
    /// Bytecode offset of the first instruction of the body; `None` for `null`.
    pub address: Option<u32>,
    /// Signature of the function: a `function<return, param…>` type.
    pub r#type: TypeValue,
}

impl FunctionValue {
    /// Return type of the function (`null` when it returns nothing).
    #[inline]
    pub fn return_type(&self) -> Option<&TypeValue> {
        self.r#type.contained.first()
    }

    /// Number of parameters the function takes.
    #[inline]
    pub fn arity(&self) -> usize {
        self.r#type.contained.len().saturating_sub(1)
    }
}
