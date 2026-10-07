use crate::{
    ast::data_type::{
        Construct,
        Expr::{self, CompoundLiteral},
        FloatWidth, FnSignature, IntegerWidth, Module, Node, Statement, Type,
    },
    keyword,
};
use anyhow::{Ok, Result, bail};
use ustr::{Ustr, UstrMap};

pub trait Lowerer {
    fn lower_from_mod_list(&self, fn_signatures: &UstrMap<FnSignature>) -> Result<Vec<Module>>;

    fn lower_to_type(&self) -> Result<Type>;

    // TODO: Change this to a router and create a function (`lower_to_*_statement`) for every statement
    fn lower_to_statement(&self) -> Result<Statement>;

    fn route_to_expr(&self) -> Result<Expr>;

    fn lower_to_fn_call_expr<'a>(&self, function: Ustr, param_list: &[Node<'a>]) -> Result<Expr>;

    fn lower_to_binary_expr(
        &self,
        operation: &str,
        first_operand: Expr,
        second_operand: Expr,
    ) -> Result<Expr>;

    fn lower_to_unary_expr(&self, operation: &str, operand: Expr) -> Result<Expr>;

    fn route_to_construct(&self, fn_signatures: &UstrMap<FnSignature>) -> Result<Construct>;

    fn lower_to_fn_construct<'a>(
        &self,
        name: Ustr,
        raw_param_list: &[Node<'a>],
        return_type: &Node<'a>,
        body: &Node<'a>,
    ) -> Result<Construct>;

    fn lower_to_use_construct<'a>(&self, lib_list: &[Node<'a>]) -> Result<Construct>;

    fn lower_to_link_construct<'a>(
        &self,
        fn_signatures: &UstrMap<FnSignature>,
        link_list: &[Node<'a>],
    ) -> Result<Construct>;

    fn lower_to_struct_construct(&self) -> Result<Construct>;

    fn lower_to_enum_construct(&self) -> Result<Construct>;

    fn lower_to_union_construct(&self) -> Result<Construct>;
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
                .map(|node| node.route_to_construct(fn_signatures))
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
        let token = match self {
            Node::AtomToken(token) => token,
            Node::List(list) => match list {
                [Node::AtomToken(keyword), r#type, dimension @ ..]
                    if keyword == keyword::c_type::MATRIX =>
                {
                    let dimension = dimension
                        .iter()
                        .map(|size| match size {
                            Node::AtomToken(size) => Ok(*size),
                            _ => bail!("expected a str but list found"),
                        })
                        .collect::<Result<_>>()?;

                    let matrix = Type::Matrix {
                        of: Box::new(r#type.lower_to_type()?),
                        dimension,
                    };

                    return Ok(matrix);
                }
                _ => {
                    bail!(
                        "Type doesn't respect the requested format of `(<array|matrix> <type> <opt size>)`"
                    )
                }
            },
        };

        let result = match token.as_str() {
            keyword::c_type::VOID => Type::Void { is_ptr: false },
            keyword::c_type::U8 => Type::Int {
                width: IntegerWidth::B8,
                signed: false,
                is_ptr: false,
            },
            keyword::c_type::U16 => Type::Int {
                width: IntegerWidth::B16,
                signed: false,
                is_ptr: false,
            },
            keyword::c_type::U32 => Type::Int {
                width: IntegerWidth::B32,
                signed: false,
                is_ptr: false,
            },
            keyword::c_type::U64 => Type::Int {
                width: IntegerWidth::B64,
                signed: false,
                is_ptr: false,
            },
            keyword::c_type::I8 => Type::Int {
                width: IntegerWidth::B8,
                signed: true,
                is_ptr: false,
            },
            keyword::c_type::I16 => Type::Int {
                width: IntegerWidth::B16,
                signed: true,
                is_ptr: false,
            },
            keyword::c_type::I32 => Type::Int {
                width: IntegerWidth::B32,
                signed: true,
                is_ptr: false,
            },
            keyword::c_type::I64 => Type::Int {
                width: IntegerWidth::B64,
                signed: true,
                is_ptr: false,
            },
            keyword::c_type::F32 => Type::Float {
                width: FloatWidth::B32,
                is_ptr: false,
            },
            keyword::c_type::F64 => Type::Float {
                width: FloatWidth::B64,
                is_ptr: false,
            },

            /*
             * Pointers
             */
            keyword::c_type::PTR_VOID => Type::Void { is_ptr: true },
            keyword::c_type::PTR_U8 => Type::Int {
                width: IntegerWidth::B8,
                signed: false,
                is_ptr: true,
            },
            keyword::c_type::PTR_U16 => Type::Int {
                width: IntegerWidth::B16,
                signed: false,
                is_ptr: true,
            },
            keyword::c_type::PTR_U32 => Type::Int {
                width: IntegerWidth::B32,
                signed: false,
                is_ptr: true,
            },
            keyword::c_type::PTR_U64 => Type::Int {
                width: IntegerWidth::B64,
                signed: false,
                is_ptr: true,
            },
            keyword::c_type::PTR_I8 => Type::Int {
                width: IntegerWidth::B8,
                signed: true,
                is_ptr: true,
            },
            keyword::c_type::PTR_I16 => Type::Int {
                width: IntegerWidth::B16,
                signed: true,
                is_ptr: true,
            },
            keyword::c_type::PTR_I32 => Type::Int {
                width: IntegerWidth::B32,
                signed: true,
                is_ptr: true,
            },
            keyword::c_type::PTR_I64 => Type::Int {
                width: IntegerWidth::B64,
                signed: true,
                is_ptr: true,
            },
            keyword::c_type::PTR_F32 => Type::Float {
                width: FloatWidth::B32,
                is_ptr: true,
            },
            keyword::c_type::PTR_F64 => Type::Float {
                width: FloatWidth::B64,
                is_ptr: true,
            },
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

        let statement = match keyword.as_str() {
            keyword::VAR => {
                let [Node::AtomToken(name), r#type, value] = keyword_body else {
                    bail!("Var format error: {:?}", keyword_body)
                };

                Statement::Var {
                    name: *name,
                    r#type: r#type.lower_to_type()?,
                    value: value.route_to_expr()?,
                }
            }
            keyword::CALL => {
                let [Node::AtomToken(function), unchecked_param_list @ ..] = keyword_body else {
                    bail!("call format error")
                };

                let mut param_list = Vec::new();

                for param in unchecked_param_list {
                    param_list.push(param.route_to_expr()?);
                }

                Statement::Expr(Expr::FnCall {
                    function: *function,
                    param_list,
                })
            }
            keyword::RETURN => {
                let [node] = keyword_body else {
                    bail!("return format error")
                };

                Statement::Return(node.route_to_expr()?)
            }
            keyword::IF => {
                let [cond, Node::List(true_path), Node::List(false_path)] = keyword_body else {
                    bail!("If's signature is incorrect")
                };

                let cond = cond.route_to_expr()?;
                let true_path = true_path
                    .iter()
                    .map(|statement| statement.lower_to_statement())
                    .collect::<Result<_>>()?;
                let false_path = false_path
                    .iter()
                    .map(|statement| statement.lower_to_statement())
                    .collect::<Result<_>>()?;

                Statement::If {
                    cond,
                    true_path,
                    false_path,
                }
            }
            keyword::WHILE => {
                let [cond, Node::List(body)] = keyword_body else {
                    bail!("While's signature is incorrect")
                };

                let cond = cond.route_to_expr()?;
                let body = body
                    .iter()
                    .map(|statement| statement.lower_to_statement())
                    .collect::<Result<_>>()?;

                Statement::While { cond, body }
            }
            keyword::BREAK => {
                let [] = keyword_body else {
                    bail!("<break> need to be lonely")
                };

                Statement::Break
            }
            keyword::CONTINUE => {
                let [] = keyword_body else {
                    bail!("<continue> need to be lonely")
                };

                Statement::Continue
            }
            keyword::LABEL => {
                let [Node::AtomToken(name)] = keyword_body else {
                    bail!("Label need a name")
                };

                Statement::Label(*name)
            }
            keyword::GOTO => {
                let [Node::AtomToken(name)] = keyword_body else {
                    bail!("Goto need a label to jump")
                };

                Statement::Goto(*name)
            }
            _ => match keyword_body {
                [expr] => Statement::Expr(expr.route_to_expr()?),
                _ => Statement::Expr(self.route_to_expr()?),
            },
        };

        Ok(statement)
    }

    fn route_to_expr(&self) -> Result<Expr> {
        let list = match self {
            Node::AtomToken(value) => return Ok(Expr::Value(*value)),
            Node::List(list) => *list,
        };

        if let [Node::AtomToken(operation), members @ ..] = list
            && operation == keyword::c_type::INIT
        {
            let compound_literal = members
                .iter()
                .map(|expr| expr.route_to_expr())
                .collect::<Result<_>>()?;

            return Ok(CompoundLiteral(compound_literal));
        }

        if let [
            Node::AtomToken(operation),
            Node::AtomToken(function),
            param_list @ ..,
        ] = list
            && operation == keyword::CALL
        {
            return self.lower_to_fn_call_expr(*function, param_list);
        }

        if let [Node::AtomToken(operation), first_operand, second_operand] = list {
            let first_operand = first_operand.route_to_expr()?;
            let second_operand = second_operand.route_to_expr()?;

            return self.lower_to_binary_expr(operation.as_str(), first_operand, second_operand);
        }

        if let [Node::AtomToken(operation), operand] = list {
            let operand = operand.route_to_expr()?;

            return self.lower_to_unary_expr(operation.as_str(), operand);
        }

        unreachable!()
    }

    fn lower_to_fn_call_expr<'b>(&self, function: Ustr, param_list: &[Node<'b>]) -> Result<Expr> {
        let param_list: Vec<_> = param_list
            .iter()
            .map(|node| node.route_to_expr())
            .collect::<Result<_>>()?;

        let expr = Expr::FnCall {
            function,
            param_list,
        };

        Ok(expr)
    }

    fn lower_to_binary_expr(
        &self,
        operation: &str,
        first_operand: Expr,
        second_operand: Expr,
    ) -> Result<Expr> {
        let first_operand = Box::new(first_operand);
        let second_operand = Box::new(second_operand);
        let op = match operation {
            keyword::operator::ADD => Expr::Addition(first_operand, second_operand),
            keyword::operator::SUB => Expr::Subtraction(first_operand, second_operand),
            keyword::operator::MUL => Expr::Multiplication(first_operand, second_operand),
            keyword::operator::DIV => Expr::Division(first_operand, second_operand),
            keyword::operator::MODULO => Expr::Modulo(first_operand, second_operand),
            keyword::operator::AND => Expr::And(first_operand, second_operand),
            keyword::operator::OR => Expr::Or(first_operand, second_operand),
            keyword::operator::EQUAL_TO => Expr::EqualTo(first_operand, second_operand),
            keyword::operator::NOT_EQUAL_TO => Expr::NotEqualTo(first_operand, second_operand),
            keyword::operator::GREATER_THAN => Expr::GreaterThan(first_operand, second_operand),
            keyword::operator::LESS_THAN => Expr::LessThan(first_operand, second_operand),
            keyword::operator::GREATER_THAN_OR_EQUAL_TO => {
                Expr::GreaterThanOrEqualTo(first_operand, second_operand)
            }
            keyword::operator::LESS_THAN_OR_EQUAL_TO => {
                Expr::LessThanOrEqualTo(first_operand, second_operand)
            }
            keyword::operator::BITWISE_AND => Expr::BitwiseAnd(first_operand, second_operand),
            keyword::operator::BITWISE_OR => Expr::BitwiseOr(first_operand, second_operand),
            keyword::operator::BITWISE_XOR => Expr::BitwiseXor(first_operand, second_operand),
            keyword::operator::BITWISE_SHIFT_LEFT => {
                Expr::BitwiseShiftLeft(first_operand, second_operand)
            }
            keyword::operator::BITWISE_SHIFT_RIGHT => {
                Expr::BitwiseShiftRight(first_operand, second_operand)
            }
            keyword::operator::ASSIGNMENT => Expr::Assignment(first_operand, second_operand),
            keyword::operator::ADD_ASSIGN => Expr::AddAssign(first_operand, second_operand),
            keyword::operator::SUB_ASSIGN => Expr::SubAssign(first_operand, second_operand),
            keyword::operator::MUL_ASSIGN => Expr::MulAssign(first_operand, second_operand),
            keyword::operator::DIV_ASSIGN => Expr::DivAssign(first_operand, second_operand),
            keyword::operator::MOD_ASSIGN => Expr::ModAssign(first_operand, second_operand),
            keyword::operator::B_AND_ASSIGN => Expr::BAndAssign(first_operand, second_operand),
            keyword::operator::B_OR_ASSIGN => Expr::BOrAssign(first_operand, second_operand),
            keyword::operator::XOR_ASSIGN => Expr::XorAssign(first_operand, second_operand),
            keyword::operator::LEFT_SHIFT_ASSIGN => {
                Expr::LeftShiftAssign(first_operand, second_operand)
            }
            keyword::operator::RIGHT_SHIFT_ASSIGN => {
                Expr::RightShiftAssign(first_operand, second_operand)
            }
            keyword::operator::ACCESS_AT => Expr::AccessAt(first_operand, second_operand),
            _ => bail!("Unrecognized binary operator \"{}\"", operation),
        };

        Ok(op)
    }

    fn lower_to_unary_expr(&self, operation: &str, operand: Expr) -> Result<Expr> {
        let operand = Box::new(operand);
        let op = match operation {
            keyword::operator::REFERENCE => Expr::Reference(operand),
            keyword::operator::DEREFERENCE => Expr::Dereference(operand),
            keyword::operator::NOT => Expr::Not(operand),
            keyword::operator::BITWISE_NOT => Expr::BitwiseNot(operand),
            _ => bail!("Unrecognized unary operator \"{}\"", operation),
        };

        Ok(op)
    }

    fn route_to_construct(&self, fn_signatures: &UstrMap<FnSignature>) -> Result<Construct> {
        let Node::List(list_slice) = self else {
            bail!("construct format error")
        };

        let [Node::AtomToken(keyword), keyword_body @ ..] = list_slice else {
            bail!("Error while unpacking the list into a construct.")
        };

        match keyword.as_str() {
            keyword::FN => {
                if let [
                    Node::AtomToken(name),
                    Node::List(raw_param_list),
                    return_type,
                    body,
                ] = keyword_body
                {
                    self.lower_to_fn_construct(*name, raw_param_list, return_type, body)
                } else {
                    bail!("Expected a function signature and body")
                }
            }
            keyword::USE => self.lower_to_use_construct(keyword_body),
            keyword::LINK => self.lower_to_link_construct(fn_signatures, keyword_body),
            keyword::STRUCT => self.lower_to_struct_construct(),
            keyword::ENUM => self.lower_to_enum_construct(),
            keyword::UNION => self.lower_to_union_construct(),
            _ => {
                bail!("Unrecognized keyword \"{}\"", keyword);
            }
        }
    }

    fn lower_to_fn_construct<'b>(
        &self,
        name: Ustr,
        raw_param_list: &[Node<'b>],
        return_type: &Node<'b>,
        body: &Node<'b>,
    ) -> Result<Construct> {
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

        Ok(Construct::Fn {
            name,
            param_list,
            return_type,
            body: instruction_list,
        })
    }

    fn lower_to_use_construct<'b>(&self, lib_list: &[Node<'b>]) -> Result<Construct> {
        let lib_list: Vec<Ustr> = lib_list
            .iter()
            .map(|lib| match lib {
                Node::AtomToken(lib) => Ok(*lib),
                Node::List(list) => bail!("Expected a library's name but found \"{:?}\"", list),
            })
            .collect::<Result<_>>()?;

        Ok(Construct::Use(lib_list))
    }

    fn lower_to_link_construct<'b>(
        &self,
        fn_signatures: &UstrMap<FnSignature>,
        link_list: &[Node<'b>],
    ) -> Result<Construct> {
        let mut fn_signatures_data: Vec<FnSignature> = Vec::new();

        for fn_name in link_list {
            let Node::AtomToken(fn_name) = fn_name else {
                bail!("Expected function name")
            };

            let Some(signature) = fn_signatures.get(fn_name) else {
                bail!("Function \"{}\" not found", fn_name)
            };

            fn_signatures_data.push(signature.clone());
        }

        Ok(Construct::Link(fn_signatures_data))
    }

    fn lower_to_struct_construct(&self) -> Result<Construct> {
        todo!()
    }

    fn lower_to_enum_construct(&self) -> Result<Construct> {
        todo!()
    }

    fn lower_to_union_construct(&self) -> Result<Construct> {
        todo!()
    }
}
