use crate::{
    ast::data_type::{Construct, Expr, FloatWidth, IntegerWidth, Module, Statement, Type},
    backend::data::{CFile, CRoot, Extension},
    semantic::decl_type::Declaration,
};
use std::fmt::Display;
use ustr::{Ustr, ustr};

pub trait ExtractCompoundLiteral {
    fn extract_compound_literal(&self) -> Option<(Type, Vec<Ustr>)>;
}

pub trait RootGenerator {
    fn generate_root(&self) -> CRoot;
}

impl ExtractCompoundLiteral for Type {
    fn extract_compound_literal(&self) -> Option<(Type, Vec<Ustr>)> {
        match self {
            Type::Matrix { of, dimension } => Some((*of.clone(), dimension.clone())),
            _ => None,
        }
    }
}

impl RootGenerator for Vec<Module> {
    fn generate_root(&self) -> CRoot {
        let mut root = CRoot {
            sub_dir_list: Vec::new(),
            file_list: Vec::new(),
        };

        let mut libraries = generate_libraries();

        root.file_list.append(&mut libraries);

        for module in self {
            let content = module.to_string();

            let file = CFile {
                name: module.name,
                extension: Extension::C,
                content,
            };

            root.file_list.push(file);
        }

        root
    }
}

impl Display for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let internal_libs = generate_libraries()
            .iter()
            .map(|file| ustr(&format!("{}.{}", file.name, file.extension)))
            .collect::<Vec<Ustr>>();
        let internal_libs = Construct::Use(internal_libs);
        let system_libs = vec![ustr("stdint.h"), ustr("stddef.h")];
        let system_libs = Construct::SysUse(system_libs);

        let result: String = self.body.iter().map(|c| c.to_string()).collect();

        write!(f, "{}\n{}\n{}", system_libs, internal_libs, result)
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
                    .map(|lib| format!("#include \"{}\"", lib))
                    .collect::<Vec<String>>()
                    .join("\n");

                writeln!(f, "{}", lib_list)
            }
            Construct::SysUse(lib_list) => {
                let lib_list = lib_list
                    .iter()
                    .map(|lib| format!("#include <{}>", lib))
                    .collect::<Vec<String>>()
                    .join("\n");

                writeln!(f, "{}", lib_list)
            }
            Construct::Link(list) => {
                let list = list
                    .iter()
                    .map(|signature| match signature {
                        Declaration::Fn {
                            name,
                            param_list,
                            return_type,
                        } => {
                            let param_list = param_list
                                .iter()
                                .map(|param| format!("{}", param))
                                .collect::<Vec<String>>()
                                .join(", ");

                            format!("{} {}({});", return_type, name, param_list)
                        }
                        Declaration::Enum { name, body } => {
                            let body = body
                                .iter()
                                .map(|(name, value)| {
                                    if let Some(value) = value {
                                        format!("{} = {},\n", name, value)
                                    } else {
                                        format!("{},\n", name)
                                    }
                                })
                                .collect::<Vec<String>>()
                                .join("");

                            format!("typedef enum {{\n{}}} {};", body, name)
                        }
                        Declaration::Struct { name, body } => {
                            let body = body
                                .iter()
                                .map(|(name, r#type)| format!("{} {};\n", r#type, name))
                                .collect::<Vec<String>>()
                                .join("");

                            format!("typedef struct {{\n{}}} {};", body, name)
                        }
                        Declaration::Union { name, body } => {
                            let body = body
                                .iter()
                                .map(|(name, r#type)| format!("{} {};\n", r#type, name))
                                .collect::<Vec<String>>()
                                .join("");

                            format!("typedef union {{\n{}}} {};", body, name)
                        }
                    })
                    .collect::<Vec<String>>()
                    .join("\n\n");

                writeln!(f, "{}", list)
            }
            Construct::Struct { name, body } => {
                let body = body
                    .iter()
                    .map(|(name, r#type)| format!("{} {};\n", r#type, name))
                    .collect::<Vec<String>>()
                    .join("");

                writeln!(f, "typedef struct {{\n{}}} {};\n", body, name)
            }
            Construct::Enum { name, body } => {
                let body = body
                    .iter()
                    .map(|(name, value)| {
                        if let Some(value) = value {
                            format!("{} = {},\n", name, value)
                        } else {
                            format!("{},\n", name)
                        }
                    })
                    .collect::<Vec<String>>()
                    .join("");

                writeln!(f, "typedef enum {{\n{}}} {};\n", body, name)
            }
            Construct::Union { name, body } => {
                let body = body
                    .iter()
                    .map(|(name, r#type)| format!("{} {};\n", r#type, name))
                    .collect::<Vec<String>>()
                    .join("");

                writeln!(f, "typedef union {{\n{}}} {};\n", body, name)
            }
        }
    }
}

impl Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Type::Void { is_ptr } => match is_ptr {
                true => "void*",
                false => "void",
            },
            Type::Int {
                width,
                signed,
                is_ptr,
            } => match (width, signed, is_ptr) {
                (IntegerWidth::B8, true, true) => "int8_t*",
                (IntegerWidth::B8, true, false) => "int8_t",
                (IntegerWidth::B8, false, true) => "uint8_t*",
                (IntegerWidth::B8, false, false) => "uint8_t",
                (IntegerWidth::B16, true, true) => "int16_t*",
                (IntegerWidth::B16, true, false) => "int16_t",
                (IntegerWidth::B16, false, true) => "uint16_t*",
                (IntegerWidth::B16, false, false) => "uint16_t",
                (IntegerWidth::B32, true, true) => "int32_t*",
                (IntegerWidth::B32, true, false) => "int32_t",
                (IntegerWidth::B32, false, true) => "uint32_t*",
                (IntegerWidth::B32, false, false) => "uint32_t",
                (IntegerWidth::B64, true, true) => "int64_t*",
                (IntegerWidth::B64, true, false) => "int64_t",
                (IntegerWidth::B64, false, true) => "uint64_t*",
                (IntegerWidth::B64, false, false) => "uint64_t",
            },
            Type::Float { width, is_ptr } => match (width, is_ptr) {
                (FloatWidth::B32, true) => "float*",
                (FloatWidth::B32, false) => "float",
                (FloatWidth::B64, true) => "double*",
                (FloatWidth::B64, false) => "double",
            },
            Type::Matrix { of, dimension: _ } => &format!("{}", *of.clone()),
            Type::UserDefined { name, is_ptr } => {
                if *is_ptr {
                    &format!("{}*", name)
                } else {
                    name.as_str()
                }
            }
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
            } => match r#type.extract_compound_literal() {
                Some((r#type, dimension)) => {
                    if dimension.is_empty() {
                        write!(f, "{} {name}[] = {};", r#type, value)
                    } else {
                        let dimension = dimension
                            .iter()
                            .map(|d| format!("[{}]", d))
                            .collect::<Vec<String>>()
                            .join("");
                        write!(f, "{} {name}{} = {};", r#type, dimension, value)
                    }
                }
                None => write!(f, "{} {name} = {};", r#type, value),
            },

            Statement::Return(expr) => write!(f, "return {};", expr),
            Statement::Scope(body) => {
                let body = body
                    .iter()
                    .map(|statement| statement.to_string())
                    .collect::<String>();

                write!(f, "{{\n{}\n}}\n", body)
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
            Expr::Addition(first, second) => write!(f, "({} + {})", first, second),
            Expr::Subtraction(first, second) => write!(f, "({} - {})", first, second),
            Expr::Multiplication(first, second) => write!(f, "({} * {})", first, second),
            Expr::Division(first, second) => write!(f, "({} / {})", first, second),
            Expr::Modulo(first, second) => write!(f, "({} % {})", first, second),
            Expr::And(first, second) => write!(f, "({} && {})", first, second),
            Expr::Or(first, second) => write!(f, "({} || {})", first, second),
            Expr::EqualTo(first, second) => write!(f, "({} == {})", first, second),
            Expr::NotEqualTo(first, second) => write!(f, "({} != {})", first, second),
            Expr::GreaterThan(first, second) => write!(f, "({} > {})", first, second),
            Expr::LessThan(first, second) => write!(f, "({} < {})", first, second),
            Expr::GreaterThanOrEqualTo(first, second) => write!(f, "({} >= {})", first, second),
            Expr::LessThanOrEqualTo(first, second) => write!(f, "({} <= {})", first, second),
            Expr::BitwiseAnd(first, second) => write!(f, "({} & {})", first, second),
            Expr::BitwiseOr(first, second) => write!(f, "({} | {})", first, second),
            Expr::BitwiseXor(first, second) => write!(f, "({} ^ {})", first, second),
            Expr::BitwiseShiftLeft(first, second) => write!(f, "({} << {})", first, second),
            Expr::BitwiseShiftRight(first, second) => write!(f, "({} >> {})", first, second),
            Expr::Assignment(first, second) => write!(f, "({} = {})", first, second),
            Expr::AddAssign(first, second) => write!(f, "({} += {})", first, second),
            Expr::SubAssign(first, second) => write!(f, "({} -= {})", first, second),
            Expr::MulAssign(first, second) => write!(f, "({} *= {})", first, second),
            Expr::DivAssign(first, second) => write!(f, "({} /= {})", first, second),
            Expr::ModAssign(first, second) => write!(f, "({} %= {})", first, second),
            Expr::BAndAssign(first, second) => write!(f, "({} &= {})", first, second),
            Expr::BOrAssign(first, second) => write!(f, "({} |= {})", first, second),
            Expr::XorAssign(first, second) => write!(f, "({} ^= {})", first, second),
            Expr::LeftShiftAssign(first, second) => write!(f, "({} <<= {})", first, second),
            Expr::RightShiftAssign(first, second) => write!(f, "({} >>= {})", first, second),
            Expr::Not(operand) => write!(f, "(!{})", operand),
            Expr::BitwiseNot(operand) => write!(f, "(~{})", operand),
            Expr::Reference(operand) => write!(f, "(&{})", operand),
            Expr::Dereference(operand) => write!(f, "(*{})", operand),
            Expr::AccessAt(first, second) => write!(f, "(*({} + {}))", first, second),
            Expr::CompoundLiteral(element_list) => {
                let element_list = element_list
                    .iter()
                    .map(|expr| expr.to_string())
                    .collect::<Vec<String>>()
                    .join(", ");

                write!(f, "{{ {} }}", element_list)
            }
            Expr::StructInitialization(element_list) => {
                let element_list = element_list
                    .iter()
                    .map(|(name, value)| format!(".{} = {}", name, value))
                    .collect::<Vec<String>>()
                    .join(", ");

                write!(f, "{{ {} }}", element_list)
            }
            Expr::MemberAccess(first, second) => write!(f, "({}.{})", first, second),
            Expr::SizeOf(operand) => write!(f, "sizeof({})", operand),
            Expr::CastTo(r#type, operand) => write!(f, "(({}) {})", r#type, operand),
            Expr::Concatenation(first, second) => write!(f, "({}, {})", first, second),
            Expr::CastToExpr(operand) => write!(f, "{}", operand),
        }
    }
}

fn generate_libraries() -> Vec<CFile> {
    vec![CFile {
        name: ustr("seawtr_types"),
        extension: Extension::H,
        content: String::from(
            "
#ifndef SEAWTR_TYPES
#define SEAWTR_TYPES

#define u8 uint8_t
#define u16 uint16_t
#define u32 uint32_t
#define u64 uint64_t
#define i8 int8_t
#define i16 int16_t
#define i32 int32_t
#define i64 int64_t
#define f32 float
#define f64 double

#endif",
        ),
    }]
}
