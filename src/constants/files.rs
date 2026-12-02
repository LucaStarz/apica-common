pub const SOURCE_EXTENSION: &str = "apc";
pub const BYTECODE_EXTENSION: &str = "apb";
pub const DISTRIBUABLE_EXTENSION: &str = "apd";
pub const DEFAULT_MAIN_FILE_PATH: &str = "src/main.apc";
pub const DEFAULT_OUTPUT_PATH: &str = "out.apb";

pub const BUILTIN_PACKAGE_NAME: &str = "APICA";

#[inline]
pub fn bytecode_file_name(app_name: &str) -> String {
    format!("{app_name}.{BYTECODE_EXTENSION}")
}

#[inline]
pub fn distribuable_file_name(app_name: &str) -> String {
    format!("{app_name}.{DISTRIBUABLE_EXTENSION}")
}
