use crate::semantic::decl_type::Declaration;
use ustr::Ustr;

/*
 * First pass of the IR (Intermediate Rappresentation)
 */

#[derive(Clone, PartialEq, Debug)]
pub enum PreMacroNode<'a> {
    AtomToken(Ustr),
    List(&'a [PreMacroNode<'a>]),
    MacroList(&'a [PreMacroNode<'a>]),
    ScopeList(&'a [PreMacroNode<'a>]),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Node<'a> {
    AtomToken(Ustr),
    List(&'a [Node<'a>]),
    ScopeList(&'a [Node<'a>]),
}

/*
 * Second pass of the IR (Intermediate Rappresentation)
 */

#[derive(Clone, Debug)]
pub enum IntegerWidth {
    B8,
    B16,
    B32,
    B64,
}

#[derive(Clone, Debug)]
pub enum FloatWidth {
    B32,
    B64,
}

#[derive(Clone, Debug)]
pub enum Type {
    Void {
        is_ptr: bool,
    },
    Int {
        width: IntegerWidth,
        signed: bool,
        is_ptr: bool,
    },
    Float {
        width: FloatWidth,
        is_ptr: bool,
    },
    Matrix {
        of: Box<Type>,
        dimension: Vec<Ustr>,
    },
    UserDefined {
        name: Ustr,
        is_ptr: bool,
    },
}

#[derive(Debug)]
pub enum Statement {
    Expr(Expr),
    Var {
        name: Ustr,
        r#type: Type,
        value: Expr,
    },
    Return(Expr),
    If {
        cond: Expr,
        true_path: Vec<Statement>,
        false_path: Vec<Statement>,
    },
    While {
        cond: Expr,
        body: Vec<Statement>,
    },
    Break,    // TODO: Add named loops and `break <loop_name>`
    Continue, // TODO: Add named loops and `continue <loop_name>`
    Label(Ustr),
    Goto(Ustr),
    Scope(Vec<Statement>),
}

#[derive(Debug)]
pub enum Expr {
    Value(Ustr),
    FnCall {
        function: Ustr,
        param_list: Vec<Expr>,
    },
    CompoundLiteral(Vec<Expr>),
    StructInitialization(Vec<(Ustr, Expr)>),

    /*
     * Binary expressions
     */
    Addition(Box<Expr>, Box<Expr>),
    Subtraction(Box<Expr>, Box<Expr>),
    Multiplication(Box<Expr>, Box<Expr>),
    Division(Box<Expr>, Box<Expr>),
    Modulo(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    EqualTo(Box<Expr>, Box<Expr>),
    NotEqualTo(Box<Expr>, Box<Expr>),
    GreaterThan(Box<Expr>, Box<Expr>),
    LessThan(Box<Expr>, Box<Expr>),
    GreaterThanOrEqualTo(Box<Expr>, Box<Expr>),
    LessThanOrEqualTo(Box<Expr>, Box<Expr>),
    BitwiseAnd(Box<Expr>, Box<Expr>),
    BitwiseOr(Box<Expr>, Box<Expr>),
    BitwiseXor(Box<Expr>, Box<Expr>),
    BitwiseShiftLeft(Box<Expr>, Box<Expr>),
    BitwiseShiftRight(Box<Expr>, Box<Expr>),
    Assignment(Box<Expr>, Box<Expr>),
    AddAssign(Box<Expr>, Box<Expr>),
    SubAssign(Box<Expr>, Box<Expr>),
    MulAssign(Box<Expr>, Box<Expr>),
    DivAssign(Box<Expr>, Box<Expr>),
    ModAssign(Box<Expr>, Box<Expr>),
    BAndAssign(Box<Expr>, Box<Expr>),
    BOrAssign(Box<Expr>, Box<Expr>),
    XorAssign(Box<Expr>, Box<Expr>),
    LeftShiftAssign(Box<Expr>, Box<Expr>),
    RightShiftAssign(Box<Expr>, Box<Expr>),
    AccessAt(Box<Expr>, Box<Expr>),
    MemberAccess(Box<Expr>, Box<Expr>),
    CastTo(Type, Box<Expr>),
    Concatenation(Box<Expr>, Box<Expr>),

    /*
     * Unary expressions
     */
    Not(Box<Expr>),
    BitwiseNot(Box<Expr>),
    Reference(Box<Expr>),
    Dereference(Box<Expr>),
    SizeOf(Box<Expr>),
    CastToExpr(Box<Expr>),
}

#[derive(Debug)]
pub enum Construct {
    Fn {
        name: Ustr,
        param_list: Vec<(Ustr, Type)>,
        return_type: Type,
        body: Vec<Statement>,
    },
    Use(Vec<Ustr>),
    SysUse(Vec<Ustr>),
    Link(Vec<Declaration>),
    Enum {
        name: Ustr,
        body: Vec<(Ustr, Option<Ustr>)>, // WARN: Check if enums' values can be of an other type (maybe in C23)
    },
    Struct {
        name: Ustr,
        body: Vec<(Ustr, Type)>,
    },
    Union {
        name: Ustr,
        body: Vec<(Ustr, Type)>,
    },
}

#[derive(Debug)]
pub struct Module {
    pub name: Ustr,
    pub body: Vec<Construct>,
}
