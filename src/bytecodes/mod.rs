pub mod apica;
pub mod builtin_function;
pub mod builtin_method;
pub mod entrypoint;
pub mod specification;
pub mod r#type;
pub mod format;

pub use apica::{APICA_BYTECODE_COUNT, ApicaBytecode};
pub use builtin_function::{BUILTIN_FUNCTION_BYTECODE_COUNT, BuiltinFunctionBytecode};
pub use builtin_method::{BUILTIN_METHOD_BYTECODE_COUNT, BuiltinMethodBytecode};
pub use entrypoint::{ENTRYPOINT_BYTECODE_COUNT, EntrypointBytecode};
pub use specification::{SPECIFICATION_BYTECODE_COUNT, SpecificationBytecode};
pub use r#type::{TYPE_BYTECODE_COUNT, TypeBytecode};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytecode_counts_and_roundtrips() {
        assert_eq!(APICA_BYTECODE_COUNT, 0x4E);
        assert_eq!(ApicaBytecode::from_u8(0x4C), Some(ApicaBytecode::BuildDict));
        assert_eq!(ApicaBytecode::from_u8(0x4D), Some(ApicaBytecode::BuildError));
        assert_eq!(ApicaBytecode::from_u8(0x4E), None);

        assert_eq!(BUILTIN_FUNCTION_BYTECODE_COUNT, 0x24);
        assert_eq!(
            BuiltinFunctionBytecode::from_u32(0x23),
            Some(BuiltinFunctionBytecode::UseShader)
        );
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x24), None);

        assert_eq!(TYPE_BYTECODE_COUNT, 13);
        assert_eq!(TypeBytecode::UnsignedInt.repr(), "uint");
    }
}