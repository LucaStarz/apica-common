# Changelog

All notable changes to `apica-common` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.14.0]

### Added

- `TypeBytecode::Set` (`0x0F`) and `Value::Set`: values held once each.
- `ApicaBytecode::Unpack` (`0x63`) and `BuiltinFunctionCallSpread` (`0x64`): a list given as
  arguments.
- `ApicaBytecode::SwitchTable` (`0x65`) and `SwitchKey`: a `switch` that goes straight to its case.
- `ApicaBytecode::LoadPlace` (`0x66`), `StorePlace` (`0x67`), `UpdatePlace` (`0x68`), `Compute`
  (`0x69`), `StepLoop` (`0x6A`) and `LoadSmall` (`0x6B`), with `OperandKind::Place`,
  `OperandKind::SmallInt` and `PlaceStep`: attributes, elements, operations and loops in one
  instruction.
- `operations::numbers::TypedOperator`: an operator whose operands have a known type.
- `bytecodes::format::compress` and `expand`: the compressed form of a bytecode file.
- Builtin function bytecodes `0xF7` to `0x189`: window, inputs, drawings, lights, images,
  interface, sounds, rays, polygons, spatial grids, files, saved data, JSON, CSV, Base64…
- Builtin method bytecodes `0x45` to `0x6A`, for lists, texts, enumerations and sets.
- `constants::enums`: `APICA::Color`, `ScalingMode`, `CursorShape`, `InputDevice`,
  `MessageBoxKind`, `SoundGroup`, `Wave`, `AudioEffect`, `Direction`, `Weekday` and `Month`.
- `constants::geometry::shapes`: the structures `APICA::Size`, `Point`, `Rect` and `RayHit`.
- `ApicaBlendMode::Multiply`, `HandleType::Emitter` and `HandleType::Grid`, and the attributes
  `spritesheet`, `frame`, `spin_min` and `spin_max` of `APICA::ParticleConfig`.
- `operations::builtins::data` and `operations::builtins::geometry`: the builtin functions on
  formats and shapes.
- `operations::assign::assign_owned` and `operations::index::{element, element_mut}`.

### Changed

- `BYTECODE_VERSION` is 6.
- The crate depends on `regex` and `miniz_oxide`.
- **Breaking**: the modules of `constants` are grouped: `input` (`keys`, `mouse_buttons`,
  `gamepad`), `graphics` (`text_align`, `blend_mode`, `easing`, `particles`, `shader_params`),
  `geometry` (`shapes`, `move_result`) and `system` (`files`, `file_mode`, `hour_format`,
  `app_info`). `constants::enums` and `constants::errors` do not move.
- **Breaking**: `operations::functions`, `methods` and `read_methods` are in
  `operations::builtins`. The operators are only reached by their function (`operations::add`),
  no longer by a module of the same name.
- Replacing an element of a list or a dict no longer copies the old one.

## [0.13.0]

### Added

- `ApicaBytecode::TextTable` (`0x5B`), `LoadText` (`0x5C`) and `BuildNamedStruct` (`0x5D`): the
  texts of a program, each one written once.
- `ApicaBytecode::Operation` (`0x5E`), `JumpOnOperation` (`0x5F`), `UpdateVariable` (`0x60`),
  `ElementGet` (`0x61`) and `BuiltinMethodCallThrough` (`0x62`), which do the work of several
  instructions, and `OperandKind`, where their operands come from.
- Builtin function bytecodes `0xE7` to `0xF6`: `After`, `Every`, `Tween`, `CancelTimer`,
  `IsTimerActive`, `ParticleConfig`, `EmitParticles`, `DrawParticles`, `ClearParticles`,
  `GetParticleCount`, `FindPath`, `BindAction`, `IsActionPressed`, `IsActionJustPressed`,
  `IsActionJustReleased` and `IsActionReleased`.
- Builtin method bytecodes `0x41` to `0x44`: `Reduce`, `Zip`, `GroupBy` and `Distinct`.
- `constants::easing` (`APICA::Easing`) and `constants::particles` (`APICA::ParticleConfig`).
- `operations::functions` and `operations::read_methods`: the builtin functions and methods that
  depend on their arguments only, shared by the compiler and the runtime.
- `operations::binary` and `operations::numbers`: an operator chosen by its opcode, with a fast
  path for the numbers.

### Changed

- `BYTECODE_VERSION` is 5.
- **Breaking**: the texts of `Value`, `StructValue` and `TypeValue` are shared (`Rc<str>`):
  copying one no longer copies its characters.
- `BuiltinMethodBytecode::source_name` and the error messages name the builtin methods in
  camelCase (`toUpper`, `isEmpty`, `removeAt`…). The bytecodes do not change.

## [0.12.0]

### Added

- `ApicaBytecode::BuildIterator` (`0x57`) and `ApicaBytecode::NextElement` (`0x58`), the
  opcodes of `foreach`.
- `bytecodes::debug`: the debug information that can follow the code of a bytecode file (the
  source line of the instructions and the names of the functions), which older runtimes
  ignore.
- `ApicaBytecode::JumpIfNotNull` (`0x59`), the opcode of `??`, and `ApicaBytecode::ElementRef`
  (`0x5A`), a reference to an element of a list or a value of a dict.
- `operations::element_step`.
- `ReferenceStep`: a reference can designate an element of a list or a value of a dict.
- Builtin function bytecodes `0xE1` to `0xE6`: `MoveRectInTilemap`, `GetAnimationFrame`,
  `WorldToScreenX`, `WorldToScreenY`, `SetCameraBounds` and `SetCameraRotation`.

### Changed

- `ReferenceValue::path` is a list of `ReferenceStep`.

### Fixed

- `assign` gives a reference variable the whole path of the new reference: a variable
  assigned `&instance.attribute` designated `instance`.
- `convert` changes the numbers held by a list or a dict: a `list<int>` converted to
  `list<float>` kept its integers, so dividing them gave integers.

## [0.11.0]

### Added

- Builtin function bytecodes `0xC1` to `0xD4`: text layout and clipping
  (`DisplayTextAlignedAt`, `DisplayTextWrappedAt`, `MeasureWrappedTextHeight`,
  `BeginClip`, `EndClip`), applications and window (`UninstallApp`, `IsWindowFocused`,
  `GetAppName`, `GetOwnVersion`), games (`CheckLinesCollision`,
  `CheckLineRectCollision`, `IsPointInPolygon`, `GetMouseDeltaX`, `GetMouseDeltaY`,
  `VibrateGamepad`, `SetBlendMode`) and files (`RenameFile`, `CopyFile`,
  `DirectoryExists`, `GetFileSize`).
- Builtin method bytecodes `0x3B` to `0x40`, which take a function: `Map`, `Filter`,
  `Find`, `Any`, `All` and `SortBy` (`BuiltinMethodBytecode::takes_function`), and
  `operations::methods::sort_by_keys`.
- `constants::errors::APP_UNINSTALL_ERROR` (`AppUninstallError`).
- Builtin function bytecodes `0xD5` to `0xE0`: drawing (`SetShaderFloat`,
  `SetShaderColor`, `DrawTilemapAt`, `DrawSprite2DRegionAt`, `DrawGradientRectangleAt`,
  `SaveScreenshot`), keys and moves (`GetLastKeyPressed`, `GetKeyName`, `MoveRect`) and
  audio (`SetSoundPan`, `FadeMusic`, `GetMusicLength`).
- `constants::move_result` (the builtin structure `APICA::MoveResult`),
  `constants::shader_params`, and `ApicaKey::from_u64`, `letter` and `name`.
- `constants::text_align` (`APICA::TextAlign`) and `constants::blend_mode`
  (`APICA::BlendMode`).

## [0.10.0]

### Added

- Builtin function bytecodes `0x8B` to `0x94`: `OpenFile`, `CloseFile`, `ReadFile`,
  `ReadLine`, `WriteFile`, `WriteLine`, `FileExists`, `DeleteFile`, `ListFiles` and
  `CreateDirectory`; `0x95`: `HexColor`.
- Builtin function bytecodes `0x96` to `0xC0`: typed text and gamepads
  (`GetCharPressed`, `IsGamepadConnected`, `IsGamepadButtonPressed`,
  `IsGamepadButtonJustPressed`, `IsGamepadButtonJustReleased`, `IsGamepadButtonReleased`,
  `GetGamepadAxis`), window and clipboard (`SetFullscreen`, `IsFullscreen`,
  `SetCursorVisible`, `GetClipboardText`, `SetClipboardText`), audio (`StopSound`,
  `SetSoundPitch`, `IsSoundPlaying`, `IsMusicPlaying`, `GetMusicPosition`, `SeekMusic`),
  colours (`GetColorRed`, `GetColorGreen`, `GetColorBlue`, `GetColorAlpha`,
  `LightenColor`, `DarkenColor`, `InvertColor`), drawing (`DrawPixelAt`,
  `DrawPolygonAt`, `DrawPolygonOutlineAt`, `DrawArcAt`, `DrawSectorAt`) and canvases
  (`CreateCanvas`, `UnloadCanvas`, `BeginCanvas`, `EndCanvas`, `ClearCanvas`,
  `DrawCanvasAt`, `DrawCanvasExAt`), and utilities (`SmoothStep`, `Fract`, `Hypot`,
  `Remap`, `FormatFloat`, `GetActualTimestamp`).
- Builtin method bytecodes `0x1F` (`Serialize`) and `0x20` (`Deserialize`), and
  `operations::serialize` / `operations::deserialize`: a text form of values that keeps
  their exact type (`list<int!>[1, -2]`, `12u`, `null<string>`, `struct<Save>{…}`).
- Builtin method bytecodes `0x21` to `0x34`: `Join`, `Repeat`, `PadLeft`, `PadRight`,
  `CharAt`, `Chars`, `Count`, `LastIndexOf`, `IsDigit`, `IsAlpha`, `IsWhitespace`,
  `TrimStart`, `TrimEnd`, `Slice`, `First`, `Last`, `Sum`, `Min`, `Max`, `Get`; and
  `0x35` to `0x37`, modifying their receiver: `Extend`, `Fill` (lists) and `Merge`
  (dictionaries), done by `call_on_place`; `0x38` to `0x3A`: `ToInt`, `ToUint` and
  `ToFloat` (strings).
- `constants::file_mode::ApicaFileMode`, the builtin enumeration `APICA::FileMode`
  (`Read` = 1, `Overwrite`, `Append`, `CreateNew`, `ReadWrite`).
- `constants::gamepad`: `ApicaGamepadButton` (`South` = 1 … `DpadRight` = 17) and
  `ApicaGamepadAxis` (`LeftX` = 1 … `RightTrigger` = 6), the builtin enumerations
  `APICA::GamepadButton` and `APICA::GamepadAxis`, and `MAX_GAMEPADS` (4).
- `values::HandleType` and `TypeValue::handle`: the resource types
  `builtin<spritesheet>`, `builtin<font>`, `builtin<shader>`, `builtin<sound>` and
  `builtin<file>` and `builtin<canvas>`, and the colour type `builtin<color>`, plain `uint` values at runtime that only
  collect their own kind at compile time. `TypeValue::without_nominal` drops the
  enumeration or handle of a type.
- Error names `FileError` and `SerializationError`.

### Changed

- `BYTECODE_VERSION` is now 4.

## [0.9.0]

### Added

- Builtin function bytecodes `0x36` to `0x59`: random (`RandomInt` … `SetRandomSeed`),
  maths (`Abs` … `Angle`), conversions (`ParseInt`, `ParseUint`, `ParseFloat`) and
  mouse (`GetMouseX` … `GetMouseWheel`).
- `constants::mouse_buttons::ApicaMouseButton`, the builtin enumeration
  `APICA::MouseButton` (`Left` = 1, `Right`, `Middle`, `Back`, `Forward`).
- Builtin function bytecodes `0x5A` to `0x66`: window and renderer size, `GetFPS`,
  `GetElapsedTime`, `MeasureTextWidth` / `Height` and the collision builtins.
- Opcode `BuiltinMethodCallWithArguments` (`0x56`): a method that does not modify its
  receiver, with arguments.
- Builtin method bytecodes `0x0E` to `0x1E` (`contains` … `shuffle`),
  `BuiltinMethodBytecode::is_property`, and in `operations::methods`: `reverse` and
  `sort` in `call_on_place`, `shuffle` with a caller-given generator, and
  `compare_values`, the order of `sort`.
- Builtin function bytecodes `0x67` to `0x6F`: `DrawSprite2DExAt`, `DrawTriangleAt`,
  `DrawTriangleOutlineAt`, `SetCamera`, `ResetCamera`, `GetMouseWorldX`,
  `GetMouseWorldY`, `RGBColor` and `RGBAColor`.
- Builtin function bytecodes `0x70` to `0x8A`: audio (`LoadSound` … `GetMasterVolume`),
  colours (`HSVColor`, `LerpColor`, `ColorWithAlpha`), easing, `Wrap`, `MoveTowards`,
  `Asin`, `Acos`, `Log`, `Exp`, `Noise2D`, `ShakeCamera`, `DisplayTextColoredAt` and
  the rounded rectangles.

### Changed

- Bytecode version 3 (`BYTECODE_VERSION`): programs using the new opcode and
  builtins are refused by older systems instead of failing on an unknown bytecode.

## [0.8.0]

### Added

- Structures: `TypeBytecode::Struct` (0x0E), whose name follows the type in bytecode;
  `TypeValue::struct_name` and `TypeValue::structure`; `Value::Struct` (`StructValue`:
  structure name and named fields). Conversion, assignment, equality (field by field),
  truthiness and `repr` (`Vector2 { x: 1, y: 2 }`) support instances.
- Opcodes `BuildStruct` (0x51), `FieldGet` (0x52), `FieldRef` (0x53) and `FieldSet`
  (0x54).
- `ReferenceValue::path`: the fields followed from the referenced slot.
- Shape builtins: `DrawRectangleAt` (0x2D), `DrawRectangleOutlineAt` (0x2E),
  `DrawCircleAt` (0x2F), `DrawCircleOutlineAt` (0x30), `DrawEllipseAt` (0x31),
  `DrawEllipseOutlineAt` (0x32) and `DrawLineAt` (0x33).
- `SpecificationBytecode::Icon` (0x0A, `icon` in source code): path of the
  application's icon.
- `constants::app_info`: name (`APICA::AppInfo`) and attributes of the builtin
  structure describing an installed application.
- Builtins `DrawSprite2DScaledAt` (0x34) and `LoadAppIcon` (0x35).
- Builtin methods that modify their receiver: `Push` (0x08), `Pop` (0x09), `Insert`
  (0x0A), `RemoveAt` (0x0B), `Remove` (0x0C) and `Clear` (0x0D)
  (`BuiltinMethodBytecode::modifies_receiver`), implemented by
  `operations::methods::call_on_place`, and the opcode `BuiltinMethodCallOnPlace`
  (0x55) that calls them on a reference to the receiver.

### Changed

- `BYTECODE_VERSION` is 2.

## [0.7.0]

### Added

- `BuiltinFunctionBytecode::GetInstalledApps` (0x2B): names of the installed
  applications. `GetAppVersion` (0x2C): the `version` spec of an installed application.
- `RESERVED_APICA_BYTECODES`: opcode values below `APICA_BYTECODE_COUNT` that name no
  opcode.

### Changed

- The errors raised by the operations use the constants of `constants::errors`
  instead of repeating their names.
- `ALL_KEY_CONSTANTS` (`(name, key)` pairs) becomes `ALL_KEYS` (the keys only).

### Removed

- Opcodes `LogicalAnd` (0x39) and `LogicalOr` (0x3A): `&&` and `||` compile to
  conditional jumps. Both values are reserved and `ApicaBytecode::from_u8` rejects them.
  The `logical_and` and `logical_or` operations remain (constant folding).
- Specifications `EndOfSpecification` (0x0000) and `IdCount` (0x0001), never emitted:
  both values are reserved and `SpecificationBytecode::from_u16` rejects them.
- `lookup_key_constant` and the `KEY_…` names of the keys, replaced by `APICA::Key`.
- `distribuable_file_name`, never used.

## [0.6.0]

### Added

- `BuiltinFunctionBytecode::LoadNewApicaDistribuable` (0x2A): installs an Apica
  Distribuable picked by the user.
- System settings: `SetSystemBirthday` (0x24) / `GetSystemBirthday` (0x25),
  `SetSystemHourFormat` (0x26) / `GetSystemHourFormat` (0x27) and
  `SetSystemFavoriteColor` (0x28) / `GetSystemFavoriteColor` (0x29).
- `constants::hour_format::ApicaHourFormat` (`H12` = 12, `H24` = 24) and
  `ALL_HOUR_FORMATS`: the members of the builtin enumeration `APICA::HourFormat`, taken
  by `SetSystemHourFormat` and returned by `GetSystemHourFormat`.
- `DISTRIBUABLE_EXTENSION` (`apd`) and `distribuable_file_name`: an `.apd` file is a ZIP
  archive holding `<NAME>.apb` and the asset directories of the application.
- Error name `DISTRIBUABLE_INSTALL_ERROR` (`DistribuableInstallError`).

## [0.5.0]

### Added

- `TypeBytecode::Function` (`function<return, param…>`): the first contained type is the
  return type, `null` for a function that returns nothing.
- `Value::Function(FunctionValue)`: the bytecode address of a function body and its
  signature. Supported by `assign`, `convert`, `equals` (same address), `repr`
  (`function<int!, int!>!@120`), `logical_not` and `boolean_state`.
- Opcodes `LoadFunction` (0x4E), `Lambda` (0x4F) and `CallValue` (0x50).
- `TypeValue::enum_name` and `TypeValue::enumeration(name, nullable)`: compile-time
  `enum<Name>` types. An enumeration is a `uint` at runtime: the name is never encoded
  in bytecode. `can_collect` only lets an enumeration collect values of the same
  enumeration, while other numeric types collect enumeration values.

### Changed

- `TypeValue::can_collect` on function types: the return type is covariant (and a
  `function<null, …>` collects any return type), the parameter types are
  contravariant.

## [0.4.2]

### Changed

- `repr_type` renders types as `<type>` (for example `<list<int!>!>`), which is also
  how a `type` value converts to `string`. `TypeValue`'s `Display` is unchanged
  (`list<int!>!`, the source syntax).
- Error messages show types with `repr_type`: `Cannot convert value to target type
  <int!>`, `Invalid key type for dictionary expecting <string!>`,
  `Index must be an <int> or a <uint>`.

## [0.4.1]

### Added

- `ApicaBytecode::BuildError` (`0x4D`): pops `details` (nullable `string`) then `name`
  (`string!`) and pushes a new `error!` value. Used by the compiler for
  `error(name, details)`. Bytecode files that do not use it are unchanged.

## [0.4.0]

First tracked release. Complete rewrite of the crate: the `elements` module and the
per-type value files (`int.rs`, `float.rs`, `string.rs`, …) are replaced by a single
`Value` enum, standalone operation functions and shared constants.

### Added

#### Bytecodes (`bytecodes`)

- `ApicaBytecode` (`u8`, 77 opcodes, `0x00`–`0x4C`):
  - Control: `Halt`, `NoOperation`, `Specification`, `Entrypoint`.
  - Stack: `LoadConst`, `LoadNull`, `LoadTrue`, `LoadFalse`, `BuildList`, `BuildDict`,
    `BuildType`, `Pop`, `Dup`.
  - Scopes & variables: `EnterScope`, `ExitScope`, `DeclareVar`, `DeclareConst`,
    `LoadVar`, `StoreVar`, `LoadGlobal`, `StoreGlobal`.
  - Calls: `Call`, `BuiltinFunctionCall`, `BuiltinMethodCall`.
  - Arithmetic & bitwise operators, each with its compound assignment variant
    (`Add`/`AddAssignment`, `Subtract`, `Multiply`, `Divide`, `Modulo`, `LeftShift`,
    `RightShift`, `BitwiseAnd`, `BitwiseOr`, `BitwiseXor`), plus `Assign`, `Negate`,
    `BitwiseNot` and prefix/postfix increments and decrements.
  - Comparison & logic: `Equals`, `NotEquals`, `LessThan`, `LessOrEquals`,
    `GreaterThan`, `GreaterOrEquals`, `LogicalNot`, `LogicalAnd`, `LogicalOr`.
  - Access: `MemberAccess`, `ConditionalMemberAccess`, `IndexAccess`, `IndexAssign`,
    `ReferenceOf`, `Dereference`, `Cast`, `Typeof`.
  - Flow: `Jump`, `JumpIfFalse`, `JumpIfTrue`, `LoopBack`, `BlankReturn`, `FilledReturn`.
  - Exceptions: `TryBegin`, `TryEnd`, `Throw`.
- `BuiltinFunctionBytecode` (`u32`, 36 functions): application lifecycle, logging
  (info / success / warning / error, with and without newline), window settings,
  keyboard state, 2D spritesheets, system language, time and date, fonts and text,
  shaders.
- `BuiltinMethodBytecode` (`u32`): `Length`, `IsEmpty`, `BinaryRepresentation`,
  `OctalRepresentation`, `HexadecimalRepresentation`, `Name`, `Details`, `StackTrace`.
- `EntrypointBytecode` (`u8`): `Init`, `Update`, `Quit`, with `name()` / `from_name()`.
- `SpecificationBytecode` (`u16`): `Title`, `Id`, `Version`, `WindowWidth`,
  `WindowHeight`, `RendererWidth`, `RendererHeight`, `LoggerActivation`, `IdCount`,
  `EndOfSpecification`, with `source_name()` / `from_source_name()` mapping to
  source-level keys (`title`, `width`, `renderer_width`, `logger`, …).
- `TypeBytecode` (`u8`, 13 types): `null`, `any`, `int`, `uint`, `float`, `bool`,
  `char`, `string`, `error`, `type`, `reference`, `list`, `dict`, with `repr()` and
  `from_name()`.
- Every bytecode enum exposes a `*_COUNT` constant and a `const` checked decoder
  (`from_u8` / `from_u16` / `from_u32`) that returns `None` for out-of-range values.
- `bytecodes::format`: `BYTECODE_VERSION` (`1`), `MAX_STRING_BYTES` (16 MiB),
  `MAX_TYPE_DEPTH` (32), `MAX_TYPE_CHILDREN` (255).

#### Values (`values`)

- `Value` enum with typed null support: each scalar variant wraps an `Option`, so
  `int`, `float`, `string`, … can be null while keeping their type. Variants:
  `Null`, `Integer`, `UnsignedInteger`, `Float`, `Boolean`, `Character` (Unicode code
  point), `String`, `Error`, `Type`, `Reference`, `List`, `Dict`.
- `Value::is_null()` and the `Value::string()` helper.
- `TypeValue`: type kind, nullability and contained types (generics such as
  `list<int>` or `dict<string, int>`).
  - `can_collect()` checks assignability (nullability, `any`, `int ← uint`,
    `float ← int/uint`, recursive check of contained types).
  - `Display` renders types like `list<int!>!`, where `!` marks a non-nullable type.
- `ErrorValue` (name, details, stack trace), `ListValue` (items + element type),
  `ReferenceValue` (slot index + pointed type).
- `DictValue` and `DictKey`: dictionaries keyed by scalar values (`int`, `uint`,
  `bool`, `char`, `string`); other key types raise a `TypeError`.

#### Results (`results`)

- `Element` (a value plus an `ElementModifier` with `not_nullable` and `constant` flags).
- `Signal` (a value plus a `SignalModifier` with `is_error`, `is_return`, `is_break`,
  `is_continue` flags), with constructors for the standard runtime errors.
- `OperationResult = Result<Element, Signal>`.

#### Operations (`operations`)

- Arithmetic: `add`, `subtract`, `multiply`, `divide`, `modulo`, `negate`, with
  implicit numeric promotion between `int`, `uint`, `float`, `bool` and `char`, and
  wrapping integer arithmetic.
  - `add` concatenates strings with any value's representation.
  - `multiply` repeats strings and lists.
  - `divide` and `modulo` raise `ZeroDivisionError`.
- Bitwise: `bitwise_and`, `bitwise_or`, `bitwise_xor`, `bitwise_not`, `left_shift`,
  `right_shift`. Shifts reject negative amounts (`NegativeOperandError`) and yield
  `0` when the amount reaches the type width.
- Comparison: `equals`, `not_equals`, `less_than`, `less_or_equals`, `greater_than`,
  `greater_or_equals`, with cross-type numeric comparison (correct when comparing
  signed and unsigned values) and deep equality for lists and dictionaries.
- Logic: `logical_not`, `logical_and`, `logical_or`, based on the truthiness rules of
  `utils::boolean_state`.
- Mutation: `assign` (with implicit conversion to the target's type),
  `left_increment`, `right_increment`, `left_decrement`, `right_decrement`. These
  enforce `constant` (`ConstantMutationError`) and `not_nullable` (`NullabilityError`).
- Indexing: `index` and `index_assign` for lists, strings (by code point) and
  dictionaries. Negative indices count from the end. Errors: `IndexOutOfBoundsError`,
  `KeyError`, `ConstantAssignError`.
- Conversion: `convert(element, target, auto)` converts between all types, recursively
  for lists and dictionaries. `auto = true` restricts it to implicit conversions;
  `auto = false` allows explicit casts.
- Representation: `repr`, `repr_value`, `repr_type`, `repr_error`, `repr_list`,
  `repr_dict` (dictionary entries are sorted by key, so output is deterministic).

#### Constants (`constants`)

- `constants::errors`: names of all runtime errors (`NullOperationError`,
  `TypeError`, `KeyError`, `CastError`, `ArgumentError`, …).
- `constants::files`: `apc` source and `apb` bytecode extensions, default paths
  (`src/main.apc`, `out.apb`), builtin package name (`APICA`), `bytecode_file_name()`.
- `constants::keys`: `ApicaKey` enum (letters, digits, arrows, modifiers, `F1`–`F12`),
  the `ALL_KEY_CONSTANTS` table (`KEY_A`, `KEY_LSHIFT`, …) and `lookup_key_constant()`.

#### Utilities (`utils`)

- `boolean_state()`: truthiness of any `Value`.
- `InternalError` enum.
- `utils::chars`: `character_to_utf8()` (invalid code points become `U+FFFD`) and
  `count_utf8_codepoints()`.

#### Tooling

- GitHub Actions workflow `release.yml`: on every push to `main`, it runs
  `cargo test --all-targets --locked`, then creates a `vX.Y.Z` tag and a GitHub
  release when the version in `Cargo.toml` changes.
- Release profile: `opt-level = 3`, thin LTO, `codegen-units = 1`, `panic = "abort"`.
- MIT license declared in `Cargo.toml`.

### Changed

- The crate no longer has any external dependency (`num_enum` and `bitflags` removed).
  Bytecode decoding and modifiers are implemented by hand.

### Removed

- The `elements` module (`Element` and `Modifier` moved to `results`).
- The per-type value modules (`array`, `bool`, `char`, `float`, `int`, `uint`, `list`,
  `null`, `reference`, `string`, `error`, `value`, `value_type`, `common`), replaced by
  the `Value` enum and the `operations` module.
- `bytecodes::types` (replaced by `bytecodes::type` / `TypeBytecode`).
- The previous `ci-cd.yml` workflow (replaced by `release.yml`).

[Unreleased]: https://github.com/LucaStarz/apica-common/compare/v0.13.0...HEAD
[0.13.0]: https://github.com/LucaStarz/apica-common/releases/tag/v0.13.0
[0.12.0]: https://github.com/LucaStarz/apica-common/releases/tag/v0.12.0
[0.11.0]: https://github.com/LucaStarz/apica-common/releases/tag/v0.11.0
[0.10.0]: https://github.com/LucaStarz/apica-common/releases/tag/v0.10.0
[0.9.0]: https://github.com/LucaStarz/apica-common/releases/tag/v0.9.0
[0.8.0]: https://github.com/LucaStarz/apica-common/releases/tag/v0.8.0
[0.7.0]: https://github.com/LucaStarz/apica-common/releases/tag/v0.7.0
[0.6.0]: https://github.com/LucaStarz/apica-common/releases/tag/v0.6.0
[0.5.0]: https://github.com/LucaStarz/apica-common/releases/tag/v0.5.0
[0.4.2]: https://github.com/LucaStarz/apica-common/releases/tag/v0.4.2
[0.4.1]: https://github.com/LucaStarz/apica-common/releases/tag/v0.4.1
[0.4.0]: https://github.com/LucaStarz/apica-common/releases/tag/v0.4.0
