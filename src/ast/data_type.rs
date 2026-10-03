use ustr::Ustr;

/*
 * First pass of the IR (Intermediate Rappresentation)
 */

#[derive(PartialEq, Debug)]
pub enum Node<'a> {
    AtomToken(Ustr),
    List(&'a [Node<'a>]),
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

#[derive(Clone, Default, Debug)]
pub enum Type {
    #[default]
    Void,
    Int {
        width: IntegerWidth,
        signed: bool,
    },
    Float(FloatWidth),
    Ptr(Box<Type>),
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
    While,
    Break,
    Continue,
    Goto,
}

#[derive(Debug)]
pub enum Expr {
    Value(Ustr),
    FnCall {
        function: Ustr,
        param_list: Vec<Expr>,
    },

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

    /*
     * Unary expressions
     */
    Not(Box<Expr>),
    BitwiseNot(Box<Expr>),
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
    /// (name, param_type_list, return_type)
    Link(Vec<FnSignature>),
    Struct {
        name: String,
        body: Vec<(String, Type)>,
    },
    Enum {
        name: String,
        body: Vec<i32>, // WARN: Check if enums' values can be of an other type (maybe in C23)
    },
    Union {
        name: String,
        body: Vec<(String, Type)>,
    },
    // TODO: Add maybe something like class enums and tagged union?
}

#[derive(Debug)]
pub struct Module {
    pub name: Ustr,
    pub body: Vec<Construct>,
}

#[derive(Clone, Debug)]
pub struct FnSignature {
    pub name: Ustr,
    pub param_list: Vec<Type>,
    pub return_type: Type,
}
