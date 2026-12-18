# apica-common

Shared core of the Apica system. This crate defines everything the Apica compiler and
the Apica runtime must agree on: the bytecode format, the value model and the semantics
of every operator.

It has no external dependencies.

## Contents

| Module       | Purpose                                                                                       |
| ------------ | --------------------------------------------------------------------------------------------- |
| `bytecodes`  | Opcodes, builtin functions and methods, entrypoints, specification fields, types, format limits, debug information |
| `values`     | The `Value` enum (with typed nulls) and `TypeValue` (with the compile-time `HandleType`), `ListValue`, `DictValue`, `ErrorValue`, `ReferenceValue`, `StructValue` |
| `results`    | `Element` (value + modifiers), `Signal` (errors and control flow), `OperationResult`           |
| `operations` | Arithmetic, bitwise, comparison, logical, assignment, indexing, conversion, `repr`, `serialize` / `deserialize`, and in `builtins` the builtin functions and methods that depend on their arguments only (also run by the compiler on constants) |
| `constants`  | Error names and builtin enumerations, and by domain: `input` (keys, mouse, gamepads), `graphics` (alignments, blendings, easings, particles, shaders), `geometry` (shapes, collisions), `system` (files, applications, hour formats) |
| `utils`      | Truthiness (`boolean_state`) and UTF-8 helpers                                                |

## Usage

```toml
[dependencies]
apica-common = { git = "https://github.com/LucaStarz/apica-common", tag = "vX.Y.Z" }
```

```rust
use apica_common::operations::{add, repr};
use apica_common::results::Element;
use apica_common::values::Value;

let a = Element::init(Value::Integer(Some(10)));
let b = Element::init(Value::Float(Some(2.5)));

let sum = add(&a, &b).unwrap();
assert_eq!(repr(&sum), "12.5");
```

## Development

```sh
cargo test
```

Every push to `main` runs the tests. When the version in `Cargo.toml` changes, it also
creates a release tagged `vX.Y.Z`. See [CHANGELOG.md](CHANGELOG.md) for the history.

## License

MIT — see [LICENSE](LICENSE).
