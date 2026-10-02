use crate::data_type::{
    CFile, CRoot, Construct, Expr, FloatWidth, IntegerWidth, Module, Statement, Type,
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
            Statement::If => todo!(),
            Statement::While => todo!(),
            Statement::Break => todo!(),
            Statement::Continue => todo!(),
            Statement::Goto => todo!(),
            Statement::Var {
                name,
                r#type,
                value,
            } => {
                write!(f, "{} {name} = {};", r#type, value)
            }
            Statement::Return(expr) => {
                write!(f, "return {};", expr)
            }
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
        }
    }
}
