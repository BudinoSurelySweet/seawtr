use crate::{
    ast::data_type::{Construct, Expr, FloatWidth, IntegerWidth, Module, Statement, Type},
    backend::data::{CFile, CRoot},
};
use std::fmt::Display;

pub trait RootGenerator {
    fn generate_root(&self) -> CRoot;
}

impl RootGenerator for Vec<Module> {
    fn generate_root(&self) -> CRoot {
        let mut root = CRoot {
            sub_dir_list: Vec::new(),
            file_list: Vec::new(),
        };

        for module in self {
            let content = module.to_string();

            let file = CFile {
                name: module.name,
                content,
            };

            root.file_list.push(file);
        }

        root
    }
}

impl Display for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let result: String = self.body.iter().map(|c| c.to_string()).collect();

        write!(f, "{}", result)
    }
}

impl Display for Construct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Construct::Fn {
                name,
                param_list,
                return_type,
                body,
            } => {
                let return_type = return_type.to_string();

                let param_list = param_list
                    .iter()
                    .map(|(name, r#type)| format!("{} {name}", r#type))
                    .collect::<Vec<String>>()
                    .join(", ");

                let body = body
                    .iter()
                    .map(|statement| statement.to_string())
                    .collect::<Vec<String>>()
                    .join("\n");

                writeln!(f, "\n{return_type} {name}({param_list}) {{\n{body} \n}}")
            }
            Construct::Use(lib_list) => {
                let lib_list = lib_list
                    .iter()
                    .map(|lib| format!("#include <{}>", lib))
                    .collect::<Vec<String>>()
                    .join("\n");

                writeln!(f, "{}", lib_list)
            }
            Construct::Link(fn_list) => {
                let fn_list = fn_list
                    .iter()
                    .map(|signature| {
                        let param_list = signature
                            .param_list
                            .iter()
                            .map(|param| format!("{}", param))
                            .collect::<Vec<String>>()
                            .join(", ");

                        format!(
                            "{} {}({});",
                            signature.return_type, signature.name, param_list
                        )
                    })
                    .collect::<Vec<String>>()
                    .join("\n");

                writeln!(f, "{}", fn_list)
            }
            Construct::Struct { name: _, body: _ } => todo!(),
            Construct::Enum { name: _, body: _ } => todo!(),
            Construct::Union { name: _, body: _ } => todo!(),
        }
    }
}

impl Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Type::Void => "void",
            Type::Int { width, signed } => match (width, signed) {
                (IntegerWidth::B8, true) => "signed char",
                (IntegerWidth::B8, false) => "unsigned char",
                (IntegerWidth::B16, true) => "short int",
                (IntegerWidth::B16, false) => "unsigned short int",
                (IntegerWidth::B32, true) => "int",
                (IntegerWidth::B32, false) => "unsigned int",
                (IntegerWidth::B64, true) => "long long int",
                (IntegerWidth::B64, false) => "unsigned long long int",
            },
            Type::Float(float_width) => match float_width {
                FloatWidth::B32 => "float",
                FloatWidth::B64 => "double",
            },
            Type::Ptr(_) => todo!(),
        };

        write!(f, "{}", s)
    }
}

impl Display for Statement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Statement::Expr(expr) => write!(f, "{};", expr),
            Statement::If {
                cond,
                true_path,
                false_path,
            } => {
                let true_path = true_path
                    .iter()
                    .map(|statement| statement.to_string())
                    .collect::<String>();

                if false_path.is_empty() {
                    write!(f, "if ({}) {{ {} }}", cond, true_path)
                } else {
                    let false_path = false_path
                        .iter()
                        .map(|statement| statement.to_string())
                        .collect::<String>();

                    write!(
                        f,
                        "if ({}) {{\n{}\n}} else {{\n{}\n}}",
                        cond, true_path, false_path
                    )
                }
            }
            Statement::While { cond, body } => {
                let body = body
                    .iter()
                    .map(|statement| statement.to_string())
                    .collect::<String>();

                write!(f, "while ({}) {{\n{}\n}}", cond, body)
            }
            Statement::Break => write!(f, "break;"),
            Statement::Continue => write!(f, "continue;"),
            Statement::Label(label) => write!(f, "{}:;", label),
            Statement::Goto(label) => write!(f, "goto {};", label),
            Statement::Var {
                name,
                r#type,
                value,
            } => write!(f, "{} {name} = {};", r#type, value),

            Statement::Return(expr) => write!(f, "return {};", expr),
        }
    }
}

impl Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Value(value) => write!(f, "{}", value),
            Expr::FnCall {
                function,
                param_list,
            } => {
                let param_list = param_list
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(", ");

                write!(f, "{function}({param_list})")
            }
            Expr::Addition(first, second) => {
                write!(f, "({} + {})", first, second)
            }
            Expr::Subtraction(first, second) => {
                write!(f, "({} - {})", first, second)
            }
            Expr::Multiplication(first, second) => {
                write!(f, "({} * {})", first, second)
            }
            Expr::Division(first, second) => {
                write!(f, "({} / {})", first, second)
            }
            Expr::Modulo(first, second) => {
                write!(f, "({} % {})", first, second)
            }
            Expr::And(first, second) => {
                write!(f, "({} && {})", first, second)
            }
            Expr::Or(first, second) => {
                write!(f, "({} || {})", first, second)
            }
            Expr::EqualTo(first, second) => {
                write!(f, "({} == {})", first, second)
            }
            Expr::NotEqualTo(first, second) => {
                write!(f, "({} != {})", first, second)
            }
            Expr::GreaterThan(first, second) => {
                write!(f, "({} > {})", first, second)
            }
            Expr::LessThan(first, second) => {
                write!(f, "({} < {})", first, second)
            }
            Expr::GreaterThanOrEqualTo(first, second) => {
                write!(f, "({} >= {})", first, second)
            }
            Expr::LessThanOrEqualTo(first, second) => {
                write!(f, "({} <= {})", first, second)
            }
            Expr::BitwiseAnd(first, second) => {
                write!(f, "({} & {})", first, second)
            }
            Expr::BitwiseOr(first, second) => {
                write!(f, "({} | {})", first, second)
            }
            Expr::BitwiseXor(first, second) => {
                write!(f, "({} ^ {})", first, second)
            }
            Expr::BitwiseShiftLeft(first, second) => {
                write!(f, "({} << {})", first, second)
            }
            Expr::BitwiseShiftRight(first, second) => {
                write!(f, "({} >> {})", first, second)
            }
            Expr::Assignment(first, second) => {
                write!(f, "({} = {})", first, second)
            }
            Expr::Not(operand) => {
                write!(f, "!{}", operand)
            }
            Expr::BitwiseNot(operand) => {
                write!(f, "~{}", operand)
            }
        }
    }
}
