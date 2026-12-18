pub mod apica;
pub mod builtin_function;
pub mod builtin_method;
pub mod entrypoint;
pub mod specification;
pub mod r#type;
pub mod debug;
pub mod format;

pub use apica::{APICA_BYTECODE_COUNT, ApicaBytecode, OperandKind, PlaceStep, RESERVED_APICA_BYTECODES, SwitchKey};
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
        assert_eq!(APICA_BYTECODE_COUNT, 0x6C);
        assert_eq!(ApicaBytecode::from_u8(0x4C), Some(ApicaBytecode::BuildDict));
        assert_eq!(ApicaBytecode::from_u8(0x4D), Some(ApicaBytecode::BuildError));
        assert_eq!(ApicaBytecode::from_u8(0x50), Some(ApicaBytecode::CallValue));
        assert_eq!(ApicaBytecode::from_u8(0x51), Some(ApicaBytecode::BuildStruct));
        assert_eq!(ApicaBytecode::from_u8(0x54), Some(ApicaBytecode::FieldSet));
        assert_eq!(ApicaBytecode::from_u8(0x55), Some(ApicaBytecode::BuiltinMethodCallOnPlace));
        assert_eq!(ApicaBytecode::from_u8(0x56), Some(ApicaBytecode::BuiltinMethodCallWithArguments));
        assert_eq!(ApicaBytecode::from_u8(0x57), Some(ApicaBytecode::BuildIterator));
        assert_eq!(ApicaBytecode::from_u8(0x58), Some(ApicaBytecode::NextElement));
        assert_eq!(ApicaBytecode::from_u8(0x59), Some(ApicaBytecode::JumpIfNotNull));
        assert_eq!(ApicaBytecode::from_u8(0x5A), Some(ApicaBytecode::ElementRef));
        assert_eq!(ApicaBytecode::from_u8(0x5B), Some(ApicaBytecode::TextTable));
        assert_eq!(ApicaBytecode::from_u8(0x62), Some(ApicaBytecode::BuiltinMethodCallThrough));
        assert_eq!(ApicaBytecode::from_u8(0x63), Some(ApicaBytecode::Unpack));
        assert_eq!(ApicaBytecode::from_u8(0x64), Some(ApicaBytecode::BuiltinFunctionCallSpread));
        assert_eq!(ApicaBytecode::from_u8(0x65), Some(ApicaBytecode::SwitchTable));
        assert_eq!(ApicaBytecode::from_u8(0x6C), None);
        for raw in 0..10 {
            assert_eq!(OperandKind::from_u8(raw).map(|kind| kind as u8), Some(raw));
        }
        assert_eq!(OperandKind::from_u8(10), None);
        for tag in (0..8).chain([9, 0x10, 0x11]) {
            assert_eq!(PlaceStep::from_tag(tag).map(PlaceStep::tag), Some(tag));
        }
        assert_eq!(PlaceStep::from_tag(OperandKind::Place as u8), None);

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
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x36), Some(BuiltinFunctionBytecode::RandomInt));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x3D), Some(BuiltinFunctionBytecode::Abs));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x50), Some(BuiltinFunctionBytecode::ParseInt));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x59), Some(BuiltinFunctionBytecode::GetMouseWheel));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x5A), Some(BuiltinFunctionBytecode::GetWindowWidth));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x66), Some(BuiltinFunctionBytecode::IsPointInCircle));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x67), Some(BuiltinFunctionBytecode::DrawSprite2DExAt));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x6F), Some(BuiltinFunctionBytecode::RGBAColor));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x70), Some(BuiltinFunctionBytecode::LoadSound));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x7A), Some(BuiltinFunctionBytecode::HSVColor));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x87), Some(BuiltinFunctionBytecode::ShakeCamera));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x8A), Some(BuiltinFunctionBytecode::DrawRoundedRectangleOutlineAt));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x8B), Some(BuiltinFunctionBytecode::OpenFile));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x94), Some(BuiltinFunctionBytecode::CreateDirectory));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x95), Some(BuiltinFunctionBytecode::HexColor));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x96), Some(BuiltinFunctionBytecode::GetCharPressed));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xB4), Some(BuiltinFunctionBytecode::CreateCanvas));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xC0), Some(BuiltinFunctionBytecode::GetActualTimestamp));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xC1), Some(BuiltinFunctionBytecode::DisplayTextAlignedAt));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xCA), Some(BuiltinFunctionBytecode::CheckLinesCollision));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xD4), Some(BuiltinFunctionBytecode::GetFileSize));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xD5), Some(BuiltinFunctionBytecode::SetShaderFloat));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xDD), Some(BuiltinFunctionBytecode::MoveRect));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xE0), Some(BuiltinFunctionBytecode::GetMusicLength));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xE1), Some(BuiltinFunctionBytecode::MoveRectInTilemap));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xE6), Some(BuiltinFunctionBytecode::SetCameraRotation));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xE7), Some(BuiltinFunctionBytecode::After));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xF6), Some(BuiltinFunctionBytecode::IsActionReleased));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0xF7), Some(BuiltinFunctionBytecode::GetMonitorCount));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x189), Some(BuiltinFunctionBytecode::FormatNumber));
        assert_eq!(BuiltinFunctionBytecode::from_u32(0x18A), None);
        assert_eq!(BUILTIN_FUNCTION_BYTECODE_COUNT, 0x18A);

        let count = BUILTIN_METHOD_BYTECODE_COUNT as u32;
        for raw in 0..count {
            let method = BuiltinMethodBytecode::from_u32(raw);
            assert_eq!(method.map(|m| m as u32), Some(raw), "method {raw:#x}");
        }
        assert_eq!(BUILTIN_METHOD_BYTECODE_COUNT, 0x6B);
        assert_eq!(BuiltinMethodBytecode::from_u32(0x1E), Some(BuiltinMethodBytecode::Shuffle));
        assert_eq!(BuiltinMethodBytecode::from_u32(0x20), Some(BuiltinMethodBytecode::Deserialize));
        assert_eq!(BuiltinMethodBytecode::from_u32(0x21), Some(BuiltinMethodBytecode::Join));
        assert_eq!(BuiltinMethodBytecode::from_u32(0x37), Some(BuiltinMethodBytecode::Merge));
        assert_eq!(BuiltinMethodBytecode::from_u32(0x3A), Some(BuiltinMethodBytecode::ToFloat));
        assert_eq!(BuiltinMethodBytecode::from_u32(0x3B), Some(BuiltinMethodBytecode::Map));
        assert_eq!(BuiltinMethodBytecode::from_u32(0x40), Some(BuiltinMethodBytecode::SortBy));
        assert_eq!(BuiltinMethodBytecode::from_u32(0x44), Some(BuiltinMethodBytecode::Distinct));
        assert_eq!(BuiltinMethodBytecode::from_u32(0x68), Some(BuiltinMethodBytecode::Previous));
        assert_eq!(BuiltinMethodBytecode::from_u32(0x6A), Some(BuiltinMethodBytecode::IsSubsetOf));
        assert_eq!(BuiltinMethodBytecode::from_u32(0x6B), None);
        assert!(BuiltinMethodBytecode::SortBy.modifies_receiver() && !BuiltinMethodBytecode::Map.modifies_receiver());
        assert!(BuiltinMethodBytecode::All.takes_function() && !BuiltinMethodBytecode::Sort.takes_function());
        assert!(BuiltinMethodBytecode::Sort.modifies_receiver());
        assert!(BuiltinMethodBytecode::Extend.modifies_receiver() && !BuiltinMethodBytecode::Slice.modifies_receiver());
        assert!(!BuiltinMethodBytecode::Split.modifies_receiver());
        assert!(BuiltinMethodBytecode::Length.is_property() && !BuiltinMethodBytecode::Trim.is_property());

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

        assert_eq!(TYPE_BYTECODE_COUNT, 16);
        assert_eq!(TypeBytecode::from_u8(0x0E), Some(TypeBytecode::Struct));
        assert_eq!(TypeBytecode::from_u8(0x0F), Some(TypeBytecode::Set));
        // `struct<Name>` is parsed on its own, like `enum<Name>`.
        assert_eq!(TypeBytecode::from_name("struct"), None);
        assert_eq!(TypeBytecode::from_name("function"), Some(TypeBytecode::Function));
        assert_eq!(TypeBytecode::UnsignedInt.repr(), "uint");
    }
}