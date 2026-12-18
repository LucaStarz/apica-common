//! `APICA::AppInfo`: the builtin structure describing an installed application, as
//! `APICA::GetInstalledApps()` returns it.

use crate::bytecodes::{SpecificationBytecode, TypeBytecode};

/// Internal name of the structure, written `struct<APICA::AppInfo>` in source code.
pub const APP_INFO_STRUCT_NAME: &str = "APICA::AppInfo";

/// An attribute of `APICA::AppInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppInfoField {
    pub name: &'static str,
    pub field_type: TypeBytecode,
    /// Specification the attribute holds; `None` for `name`, the application's name
    /// (the name of its bytecode file), never null.
    pub spec: Option<SpecificationBytecode>,
}

const fn field(spec: SpecificationBytecode, field_type: TypeBytecode) -> AppInfoField {
    let name = match spec.source_name() {
        Some(name) => name,
        None => "",
    };
    AppInfoField { name, field_type, spec: Some(spec) }
}

/// The attributes, in declaration order (the compiler designates them by index): the
/// name, then one per specification, null when the application does not declare it.
pub const APP_INFO_FIELDS: &[AppInfoField] = &[
    AppInfoField { name: "name", field_type: TypeBytecode::String, spec: None },
    field(SpecificationBytecode::Id, TypeBytecode::String),
    field(SpecificationBytecode::Title, TypeBytecode::String),
    field(SpecificationBytecode::Version, TypeBytecode::String),
    field(SpecificationBytecode::Icon, TypeBytecode::String),
    field(SpecificationBytecode::WindowWidth, TypeBytecode::UnsignedInt),
    field(SpecificationBytecode::WindowHeight, TypeBytecode::UnsignedInt),
    field(SpecificationBytecode::RendererWidth, TypeBytecode::UnsignedInt),
    field(SpecificationBytecode::RendererHeight, TypeBytecode::UnsignedInt),
    field(SpecificationBytecode::LoggerActivation, TypeBytecode::Bool),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_specification_has_one_attribute() {
        for spec in SpecificationBytecode::SOURCE_FIELDS {
            assert_eq!(APP_INFO_FIELDS.iter().filter(|f| f.spec == Some(*spec)).count(), 1, "{spec:?}");
        }
        assert_eq!(APP_INFO_FIELDS.len(), SpecificationBytecode::SOURCE_FIELDS.len() + 1);
        assert_eq!(APP_INFO_FIELDS[0].name, "name");
        assert!(APP_INFO_FIELDS.iter().all(|f| !f.name.is_empty()));
    }
}
