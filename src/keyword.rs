/*
 * Types
 */

pub mod c_type {
    pub const VOID: &str = "void";
    pub const U8: &str = "u8";
    pub const U16: &str = "u16";
    pub const U32: &str = "u32";
    pub const U64: &str = "u64";
    pub const I8: &str = "i8";
    pub const I16: &str = "i16";
    pub const I32: &str = "i32";
    pub const I64: &str = "i64";
    pub const F32: &str = "f32";
    pub const F64: &str = "f64";
}

/*
 * Related to files
 */

pub const MOD: &str = "mod";
pub const USE: &str = "use";
pub const LINK: &str = "link";

/*
 * Constructs
 */

pub const FN: &str = "fn";
pub const STRUCT: &str = "struct";
pub const ENUM: &str = "enum";
pub const UNION: &str = "union";

/*
 * Statements
 */

pub const VAR: &str = "var";
pub const CALL: &str = "call";
pub const RETURN: &str = "ret";
pub const IF: &str = "if";
pub const WHILE: &str = "while";
pub const BREAK: &str = "break";
pub const CONTINUE: &str = "continue";
pub const GOTO: &str = "goto";

/*
 * Expressions
 */

pub mod operator {
    pub const ADD: &str = "+";
    pub const SUB: &str = "-";
    pub const MUL: &str = "*";
    pub const DIV: &str = "/";
    pub const MODULO: &str = "%";
}
