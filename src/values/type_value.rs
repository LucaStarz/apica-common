use std::fmt;
use crate::bytecodes::TypeBytecode;
use crate::values::Text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeValue {
    pub kind: TypeBytecode,
    pub is_nullable: bool,
    pub contained: Vec<TypeValue>,
    /// Compile time only: name of the enumeration an `UnsignedInt` belongs to
    /// (`enum<Color>`). An enumeration value is a plain `uint` at runtime, so this name
    /// is never written to bytecode and is always `None` in the VM.
    pub enum_name: Option<Text>,
    /// Name of the structure of a `Struct` type (`struct<Vector2>`). Unlike `enum_name`
    /// it is written to bytecode: structures exist at runtime.
    pub struct_name: Option<Text>,
    /// Compile time only: the resource a `UnsignedInt` designates (`builtin<font>`…).
    /// Like `enum_name`, a handle is a plain `uint` at runtime, so this is never
    /// written to bytecode and is always `None` in the VM.
    pub handle: Option<HandleType>,
}

/// `builtin<font>`: the written form of a [`HandleType`].
pub const BUILTIN_TYPE_NAME: &str = "builtin";

/// A value of the system carried by a `uint`: the resources `builtin<spritesheet>`,
/// `builtin<font>`, `builtin<shader>`, `builtin<sound>`, `builtin<file>`,
/// `builtin<canvas>` and `builtin<timer>` (identifiers given to an application) and
/// `builtin<color>` (an `0xAARRGGBB` colour). Each one only collects its own values, so a
/// font cannot be passed where a sound is expected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HandleType {
    Spritesheet,
    Font,
    Shader,
    Sound,
    File,
    Color,
    Canvas,
    Timer,
    /// A particle emitter (`APICA::CreateEmitter`).
    Emitter,
    /// A spatial grid (`APICA::CreateSpatialGrid`).
    Grid,
}

impl HandleType {
    pub const ALL: [Self; 10] = [
        Self::Spritesheet,
        Self::Font,
        Self::Shader,
        Self::Sound,
        Self::File,
        Self::Color,
        Self::Canvas,
        Self::Timer,
        Self::Emitter,
        Self::Grid,
    ];

    /// Name of the resource inside `builtin<…>`.
    #[inline]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Spritesheet => "spritesheet",
            Self::Font => "font",
            Self::Shader => "shader",
            Self::Sound => "sound",
            Self::File => "file",
            Self::Color => "color",
            Self::Canvas => "canvas",
            Self::Timer => "timer",
            Self::Emitter => "emitter",
            Self::Grid => "grid",
        }
    }

    #[inline]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|h| h.name() == name)
    }
}

impl TypeValue {
    #[inline]
    pub fn new(kind: TypeBytecode, is_nullable: bool) -> Self {
        Self {
            kind,
            is_nullable,
            contained: Vec::new(),
            enum_name: None,
            struct_name: None,
            handle: None,
        }
    }

    /// `struct<name>`: an instance of the structure `name`.
    #[inline]
    pub fn structure(name: impl Into<Text>, is_nullable: bool) -> Self {
        Self {
            kind: TypeBytecode::Struct,
            is_nullable,
            contained: Vec::new(),
            enum_name: None,
            struct_name: Some(name.into()),
            handle: None,
        }
    }

    /// `enum<name>`: a `uint` that only collects values of the enumeration `name`.
    #[inline]
    pub fn enumeration(name: impl Into<Text>, is_nullable: bool) -> Self {
        Self {
            kind: TypeBytecode::UnsignedInt,
            is_nullable,
            contained: Vec::new(),
            enum_name: Some(name.into()),
            struct_name: None,
            handle: None,
        }
    }

    /// A handle (`builtin<font>!`): a `uint` that only collects handles of the same
    /// kind.
    #[inline]
    pub fn handle(handle: HandleType, is_nullable: bool) -> Self {
        Self {
            kind: TypeBytecode::UnsignedInt,
            is_nullable,
            contained: Vec::new(),
            enum_name: None,
            struct_name: None,
            handle: Some(handle),
        }
    }

    /// The same type without what only the compiler knows (enumeration, handle): the
    /// plain number of arithmetic results.
    #[inline]
    pub fn without_nominal(mut self) -> Self {
        self.enum_name = None;
        self.handle = None;
        self
    }

    #[inline]
    pub fn with_contained(kind: TypeBytecode, is_nullable: bool, contained: Vec<TypeValue>) -> Self {
        Self {
            kind,
            is_nullable,
            contained,
            enum_name: None,
            struct_name: None,
            handle: None,
        }
    }

    pub fn equals(&self, other: &Self) -> bool {
        self == other
    }

    pub fn can_collect(&self, other: &TypeValue) -> bool {
        if !self.is_nullable && other.kind == TypeBytecode::Null {
            return false;
        }
        if other.kind == TypeBytecode::Null {
            return true;
        }
        if self.kind == TypeBytecode::Any || other.kind == TypeBytecode::Any {
            return true;
        }

        let kinds_ok = match (self.kind, other.kind) {
            (a, b) if a == b => true,
            (TypeBytecode::Int, TypeBytecode::UnsignedInt) => true,
            (TypeBytecode::Float, TypeBytecode::Int | TypeBytecode::UnsignedInt) => true,
            _ => false,
        };

        if !kinds_ok || self.contained.len() != other.contained.len() {
            return false;
        }
        // An enumeration only collects its own values; its values are plain numbers for
        // any other numeric type.
        if self.enum_name.is_some() && self.enum_name != other.enum_name {
            return false;
        }
        // Likewise, a handle only collects handles of its kind.
        if self.handle.is_some() && self.handle != other.handle {
            return false;
        }
        // A structure only collects instances of the same structure.
        if self.kind == TypeBytecode::Struct && self.struct_name != other.struct_name {
            return false;
        }

        if self.kind == TypeBytecode::Function {
            return self.can_collect_function(other);
        }

        self.contained
            .iter()
            .zip(other.contained.iter())
            .all(|(expected, actual)| expected.can_collect(actual))
    }
}

impl TypeValue {
    /// `function<R, P…>` collects `function<R2, P2…>` when `R` collects `R2` and every
    /// `P2` collects the matching `P`: a caller only passes `P` values and only expects an
    /// `R`. A `function<null, …>` ignores what the function returns, so it collects any
    /// return type. Both types have the same number of contained types.
    fn can_collect_function(&self, other: &TypeValue) -> bool {
        let (Some(expected_ret), Some(actual_ret)) = (self.contained.first(), other.contained.first())
        else {
            return false;
        };
        let return_ok = expected_ret.kind == TypeBytecode::Null || expected_ret.can_collect(actual_ret);
        return_ok
            && self.contained[1..]
                .iter()
                .zip(other.contained[1..].iter())
                .all(|(expected, actual)| actual.can_collect(expected))
    }
}

impl fmt::Display for TypeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(name) = &self.enum_name {
            write!(f, "enum<{name}>")?;
            if !self.is_nullable {
                write!(f, "!")?;
            }
            return Ok(());
        }
        if let Some(handle) = self.handle {
            write!(f, "{BUILTIN_TYPE_NAME}<{}>", handle.name())?;
            if !self.is_nullable {
                write!(f, "!")?;
            }
            return Ok(());
        }
        write!(f, "{}", self.kind.repr())?;
        if let Some(name) = &self.struct_name {
            write!(f, "<{name}>")?;
        }
        if !self.contained.is_empty() {
            write!(f, "<")?;
            for (i, sub) in self.contained.iter().enumerate() {
                if i > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{sub}")?;
            }
            write!(f, ">")?;
        }
        if !self.is_nullable
            && !matches!(self.kind, TypeBytecode::Null)
        {
            write!(f, "!")?;
        }
        Ok(())
    }
}