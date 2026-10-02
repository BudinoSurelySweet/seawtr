use crate::{
    data_type::{
        Construct, Expr, FloatWidth, FnSignature, IntegerWidth, Module, Node, Statement, Type,
    },
    keyword,
};
use anyhow::{Ok, Result, bail};
use ustr::{Ustr, UstrMap};

pub trait Lowerer {
    fn lower_from_mod_list(&self, fn_signatures: &UstrMap<FnSignature>) -> Result<Vec<Module>>;

    fn lower_to_type(&self) -> Result<Type>;

    fn lower_to_statement(&self) -> Result<Statement>;

    fn lower_to_expr(&self) -> Result<Expr>;

    fn lower_to_construct(&self, fn_signatures: &UstrMap<FnSignature>) -> Result<Construct>;
}

impl<'a> Lowerer for Node<'a> {
    fn lower_from_mod_list(&self, fn_signatures: &UstrMap<FnSignature>) -> Result<Vec<Module>> {
        let Node::List(list) = *self else {
            bail!("Can't lower the mod list because the node isn't a list.")
        };

        let mut module_list = Vec::new();

        for node in list {
            let Node::List([Node::AtomToken(token), Node::AtomToken(mod_name), body @ ..]) = *node
            else {
                bail!("Expected a list of modules but found something that isn't a module")
            };

            if token != keyword::MOD {
                bail!("Expected a list of modules but found something that isn't a module")
            }

            let module_body: Vec<Construct> = body
                .iter()
                .map(|node| node.lower_to_construct(fn_signatures))
                .collect::<Result<_>>()?;

            let module = Module {
                name: *mod_name,
                body: module_body,
            };

            module_list.push(module);
        }

        Ok(module_list)
    }

    fn lower_to_type(&self) -> Result<Type> {
        let Node::AtomToken(token) = self else {
            bail!(
                "Tried to lower node to type but it isn't an atom \"{:?}\"",
                self
            )
        };

        let result = match token.as_str() {
            keyword::c_type::VOID => Type::Void,
            keyword::c_type::U8 => Type::Int {
                width: IntegerWidth::B8,
                signed: false,
            },
            keyword::c_type::U16 => Type::Int {
                width: IntegerWidth::B16,
                signed: false,
            },
            keyword::c_type::U32 => Type::Int {
                width: IntegerWidth::B32,
                signed: false,
            },
            keyword::c_type::U64 => Type::Int {
                width: IntegerWidth::B64,
                signed: false,
            },
            keyword::c_type::I8 => Type::Int {
                width: IntegerWidth::B8,
                signed: true,
            },
            keyword::c_type::I16 => Type::Int {
                width: IntegerWidth::B16,
                signed: true,
            },
            keyword::c_type::I32 => Type::Int {
                width: IntegerWidth::B32,
                signed: true,
            },
            keyword::c_type::I64 => Type::Int {
                width: IntegerWidth::B64,
                signed: true,
            },
            keyword::c_type::F32 => Type::Float(FloatWidth::B32),
            keyword::c_type::F64 => Type::Float(FloatWidth::B64),
            // TODO: Add pointers support
            _ => {
                bail!("Unrecognized type \"{}\"", token.as_str())
            }
        };

        Ok(result)
    }

    fn lower_to_statement(&self) -> Result<Statement> {
        let Node::List(list_slice) = self else {
            bail!("The given node isn't a list")
        };

        if list_slice.is_empty() {
            bail!("The list is empty.")
        }

        let [Node::AtomToken(keyword), keyword_body @ ..] = list_slice else {
            bail!("Error while unpacking the list into a construct.")
        };

        match keyword.as_str() {
            keyword::VAR => {
                let [Node::AtomToken(name), r#type, value] = keyword_body else {
                    bail!("")
                };

                Ok(Statement::Var {
                    name: *name,
                    r#type: r#type.lower_to_type()?,
                    value: value.lower_to_expr()?,
                })
            }
            keyword::CALL => {
                let [Node::AtomToken(function), unchecked_param_list @ ..] = keyword_body else {
                    bail!("")
                };

                let mut param_list = Vec::new();

                for param in unchecked_param_list {
                    param_list.push(param.lower_to_expr()?);
                }

                let statement = Statement::Expr(Expr::FnCall {
                    function: *function,
                    param_list,
                });

                Ok(statement)
            }
            keyword::RETURN => {
                let [node] = keyword_body else { bail!("") };

                Ok(Statement::Return(node.lower_to_expr()?))
            }
            keyword::IF => todo!(),
            keyword::WHILE => todo!(),
            keyword::BREAK => todo!(),
            keyword::CONTINUE => todo!(),
            keyword::GOTO => todo!(),
            _ => todo!(),
        }
    }

    fn lower_to_expr(&self) -> Result<Expr> {
        let list = match self {
            Node::AtomToken(value) => return Ok(Expr::Value(*value)),
            Node::List(list) => *list,
        };

        /*
         * Function call
         */
        if let [
            Node::AtomToken(operation),
            Node::AtomToken(function),
            param_list @ ..,
        ] = list
            && operation == keyword::CALL
        {
            let param_list: Vec<_> = param_list
                .iter()
                .map(|node| node.lower_to_expr())
                .collect::<Result<_>>()?;

            let expr = Expr::FnCall {
                function: *function,
                param_list,
            };

            return Ok(expr);
        }

        /*
         * Binary expressions
         */
        if let [Node::AtomToken(operation), first_operand, second_operand] = list {
            let first_operand = first_operand.lower_to_expr()?;
            let second_operand = second_operand.lower_to_expr()?;

            return match operation.as_str() {
                keyword::operator::ADD => Ok(Expr::Addition(
                    Box::new(first_operand),
                    Box::new(second_operand),
                )),
                keyword::operator::SUB => Ok(Expr::Subtraction(
                    Box::new(first_operand),
                    Box::new(second_operand),
                )),
                keyword::operator::MUL => Ok(Expr::Multiplication(
                    Box::new(first_operand),
                    Box::new(second_operand),
                )),
                keyword::operator::DIV => Ok(Expr::Division(
                    Box::new(first_operand),
                    Box::new(second_operand),
                )),
                keyword::operator::MODULO => Ok(Expr::Modulo(
                    Box::new(first_operand),
                    Box::new(second_operand),
                )),
                _ => bail!("Unrecognized symbol \"{}\"", operation),
            };
        }

        bail!("idk what to do with this list \"{:?}\"", list)
    }

    fn lower_to_construct(&self, fn_signatures: &UstrMap<FnSignature>) -> Result<Construct> {
        let Node::List(list_slice) = self else {
            bail!("")
        };

        let [Node::AtomToken(keyword), keyword_body @ ..] = list_slice else {
            bail!("Error while unpacking the list into a construct.")
        };

        if keyword == keyword::FN
            && let [
                Node::AtomToken(name),
                Node::List(raw_param_list),
                return_type,
                body,
            ] = keyword_body
        {
            let Node::List(body) = body else {
                bail!(
                    "The body of the function \"{}\" is not a list of statement.",
                    name
                )
            };

            let param_list: Vec<(Ustr, Type)> = raw_param_list
                .iter()
                .map(|param| {
                    let Node::List(item_list) = param else {
                        bail!("Expected a list rappresenting a paramenter like `(<name> <type>)`")
                    };

                    let [Node::AtomToken(param_name), param_type] = *item_list else {
                        bail!("Expected a paramenter formatted like `(<name> <type>)`")
                    };

                    Ok((*param_name, param_type.lower_to_type()?))
                })
                .collect::<Result<_>>()?;

            let instruction_list = body
                .iter()
                .map(|node| node.lower_to_statement())
                .collect::<Result<_>>()?;

            let return_type = return_type.lower_to_type()?;

            return Ok(Construct::Fn {
                name: *name,
                param_list,
                return_type,
                body: instruction_list,
            });
        }

        if keyword == keyword::USE {
            let lib_list: Vec<Ustr> = keyword_body
                .iter()
                .map(|lib| match lib {
                    Node::AtomToken(lib) => Ok(*lib),
                    Node::List(list) => bail!("Expected a library's name but found \"{:?}\"", list),
                })
                .collect::<Result<_>>()?;

            return Ok(Construct::Use(lib_list));
        }

        if keyword == keyword::LINK {
            let mut fn_signatures_data: Vec<FnSignature> = Vec::new();

            for fn_name in keyword_body {
                let Node::AtomToken(fn_name) = fn_name else {
                    bail!("Expected function name")
                };

                let Some(signature) = fn_signatures.get(fn_name) else {
                    bail!("Function \"{}\" not found", fn_name)
                };

                fn_signatures_data.push(signature.clone());
            }

            return Ok(Construct::Link(fn_signatures_data));
        }

        bail!("Unrecognized keyword \"{}\"", keyword);
    }
}
