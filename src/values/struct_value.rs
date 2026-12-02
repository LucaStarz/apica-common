use crate::values::Value;

/// An instance of a user structure. Its fields keep their declaration order; the
/// compiler designates them by index.
#[derive(Debug, Clone, PartialEq)]
pub struct StructValue {
    /// Internal name of the structure (`Vector2`, `src/maths::Vector2`).
    pub name: Box<str>,
    /// `(name, value)` of each field; `None` for a null instance.
    pub fields: Option<Vec<(Box<str>, Value)>>,
}

impl StructValue {
    /// Plain name of the structure, without the module prefix.
    #[inline]
    pub fn plain_name(&self) -> &str {
        self.name.rsplit("::").next().unwrap_or(&self.name)
    }
}
