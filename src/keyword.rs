/*
 * Types
 */

pub mod c_type {
    pub const INIT: &str = "init";
    pub const MATRIX: &str = "matrix";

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

    pub const PTR_VOID: &str = "->void";
    pub const PTR_U8: &str = "->u8";
    pub const PTR_U16: &str = "->u16";
    pub const PTR_U32: &str = "->u32";
    pub const PTR_U64: &str = "->u64";
    pub const PTR_I8: &str = "->i8";
    pub const PTR_I16: &str = "->i16";
    pub const PTR_I32: &str = "->i32";
    pub const PTR_I64: &str = "->i64";
    pub const PTR_F32: &str = "->f32";
    pub const PTR_F64: &str = "->f64";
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
pub const LABEL: &str = "label";
pub const GOTO: &str = "goto";

/*
 * Expressions
 */

pub mod operator {
    pub const REFERENCE: &str = "->";
    pub const DEREFERENCE: &str = "<-";
    pub const ACCESS_AT: &str = "[]";

    /*
     * Arithmetic
     */
    pub const ADD: &str = "+";
    pub const SUB: &str = "-";
    pub const MUL: &str = "*";
    pub const DIV: &str = "/";
    pub const MODULO: &str = "%";

    /*
     * Logical
     */
    pub const NOT: &str = "!";
    pub const AND: &str = "&&";
    pub const OR: &str = "||";

    /*
     * Relational
     */
    pub const EQUAL_TO: &str = "==";
    pub const NOT_EQUAL_TO: &str = "!=";
    pub const GREATER_THAN: &str = ">";
    pub const LESS_THAN: &str = "<";
    pub const GREATER_THAN_OR_EQUAL_TO: &str = ">=";
    pub const LESS_THAN_OR_EQUAL_TO: &str = "<=";

    /*
     * Bitwise
     */
    pub const BITWISE_NOT: &str = "~";
    pub const BITWISE_AND: &str = "&";
    pub const BITWISE_OR: &str = "|";
    pub const BITWISE_XOR: &str = "^";
    pub const BITWISE_SHIFT_LEFT: &str = "<<";
    pub const BITWISE_SHIFT_RIGHT: &str = ">>";

    /*
     * Assignment
     */
    pub const ASSIGNMENT: &str = "=";
    pub const ADD_ASSIGN: &str = "+=";
    pub const SUB_ASSIGN: &str = "-=";
    pub const MUL_ASSIGN: &str = "*=";
    pub const DIV_ASSIGN: &str = "/=";
    pub const MOD_ASSIGN: &str = "%=";
    pub const B_AND_ASSIGN: &str = "&=";
    pub const B_OR_ASSIGN: &str = "|=";
    pub const XOR_ASSIGN: &str = "^=";
    pub const LEFT_SHIFT_ASSIGN: &str = "<<=";
    pub const RIGHT_SHIFT_ASSIGN: &str = ">>=";
}
