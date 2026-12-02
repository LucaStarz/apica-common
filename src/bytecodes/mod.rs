pub mod apica;
pub mod builtin_function;
pub mod builtin_method;
pub mod entrypoint;
pub mod specification;
pub mod r#type;
pub mod format;

pub use apica::{APICA_BYTECODE_COUNT, ApicaBytecode, RESERVED_APICA_BYTECODES};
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
        assert_eq!(APICA_BYTECODE_COUNT, 0x56);
        assert_eq!(ApicaBytecode::from_u8(0x4C), Some(ApicaBytecode::BuildDict));
        assert_eq!(ApicaBytecode::from_u8(0x4D), Some(ApicaBytecode::BuildError));
        assert_eq!(ApicaBytecode::from_u8(0x50), Some(ApicaBytecode::CallValue));
        assert_eq!(ApicaBytecode::from_u8(0x51), Some(ApicaBytecode::BuildStruct));
        assert_eq!(ApicaBytecode::from_u8(0x54), Some(ApicaBytecode::FieldSet));
        assert_eq!(ApicaBytecode::from_u8(0x55), Some(ApicaBytecode::BuiltinMethodCallOnPlace));
        assert_eq!(ApicaBytecode::from_u8(0x56), None);

        // `from_u32` transmutes: every value below the count must be a declared builtin.
        let count = BUILTIN_FUNCTION_BYTECODE_COUNT as u32;
        for raw in 0..count {
            let builtin = BuiltinFunctionBytecode::from_u32(raw);
            assert_eq!(builtin.map(|b| b as u32), Some(raw), "builtin {raw:#x}");
        }
        assert_eq!(BuiltinFunctionBytecode::from_u32(count), None);
        assert_eq!(
            BuiltinFunctionBytecode::from_u32(0x23),
            Some(BuiltinFunctionBytecode::UseShader)
        );
        assert_eq!(
            BuiltinFunctionBytecode::from_u32(0x2A),
            Some(BuiltinFunctionBytecode::LoadNewApicaDistribuable)
        );
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x2C), Some(BuiltinFunctionBytecode::GetAppVersion));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x2D), Some(BuiltinFunctionBytecode::DrawRectangleAt));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x33), Some(BuiltinFunctionBytecode::DrawLineAt));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x35), Some(BuiltinFunctionBytecode::LoadAppIcon));

        // Reserved values name no variant.
        for &raw in apica::RESERVED_APICA_BYTECODES {
            assert_eq!(ApicaBytecode::from_u8(raw), None, "opcode {raw:#x}");
        }
        assert_eq!(ApicaBytecode::from_u8(0x38), Some(ApicaBytecode::LogicalNot));
        assert_eq!(ApicaBytecode::from_u8(0x3B), Some(ApicaBytecode::MemberAccess));
        assert_eq!(SpecificationBytecode::from_u16(0), None);
        assert_eq!(SpecificationBytecode::from_u16(1), None);
        assert_eq!(SpecificationBytecode::from_u16(2), Some(SpecificationBytecode::Title));
        assert_eq!(SpecificationBytecode::from_u16(9), Some(SpecificationBytecode::LoggerActivation));
        assert_eq!(SpecificationBytecode::from_u16(0x0A), Some(SpecificationBytecode::Icon));
        assert_eq!(SpecificationBytecode::from_source_name("icon"), Some(SpecificationBytecode::Icon));
        assert_eq!(SpecificationBytecode::from_u16(11), None);

        assert_eq!(TYPE_BYTECODE_COUNT, 15);
        assert_eq!(TypeBytecode::from_u8(0x0E), Some(TypeBytecode::Struct));
        // `struct<Name>` is parsed on its own, like `enum<Name>`.
        assert_eq!(TypeBytecode::from_name("struct"), None);
        assert_eq!(TypeBytecode::from_name("function"), Some(TypeBytecode::Function));
        assert_eq!(TypeBytecode::UnsignedInt.repr(), "uint");
    }
}