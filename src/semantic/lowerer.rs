use crate::{
    ast::data_type::{Construct, Expr, FloatWidth, IntegerWidth, Module, Node, Statement, Type},
    keyword,
    semantic::decl_type::Declaration,
};
use anyhow::{Ok, Result, bail};
use ustr::{Ustr, UstrMap};

pub trait Lowerer<'a> {
    fn lower_from_mod_list(&self, declarations: &UstrMap<Declaration>) -> Result<Vec<Module>>;

    fn lower_to_type(&self) -> Result<Type>;

    // TODO: Change this to a router and create a function (`lower_to_*_statement`) for every statement
    fn lower_to_statement(&self) -> Result<Statement>;

    fn route_to_expr(&self) -> Result<Expr>;

    fn lower_to_fn_call_expr(&self, function: Ustr, param_list: &[Node<'a>]) -> Result<Expr>;

    fn lower_to_binary_expr(
        &self,
        operation: &str,
        first_operand: &Node<'a>,
        second_operand: &Node<'a>,
    ) -> Result<Expr>;

    fn lower_to_unary_expr(&self, operation: &str, operand: Expr) -> Result<Expr>;

    fn route_to_construct(&self, fn_signatures: &UstrMap<Declaration>) -> Result<Construct>;

    fn lower_to_fn_construct(
        &self,
        name: Ustr,
        raw_param_list: &[Node<'a>],
        return_type: &Node<'a>,
        body: &Node<'a>,
    ) -> Result<Construct>;

    fn lower_to_use_construct(&self, lib_list: &[Node<'a>]) -> Result<Construct>;

    fn lower_to_sys_use_construct(&self, lib_list: &[Node<'a>]) -> Result<Construct>;

    fn lower_to_link_construct(
        &self,
        decl_list: &UstrMap<Declaration>,
        link_list: &[Node<'a>],
    ) -> Result<Construct>;

    fn lower_to_struct_construct(name: Ustr, body: &[Node<'a>]) -> Result<Construct>;

    fn lower_to_enum_construct(name: Ustr, body: &[Node<'a>]) -> Result<Construct>;

    fn lower_to_union_construct(name: Ustr, body: &[Node<'a>]) -> Result<Construct>;
}

impl<'a> Lowerer<'a> for Node<'a> {
    fn lower_from_mod_list(&self, declarations: &UstrMap<Declaration>) -> Result<Vec<Module>> {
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
                .map(|node| node.route_to_construct(declarations))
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
        let (token, is_ptr) = match self {
            Node::AtomToken(token) => (token, false),
            Node::List(list) => match list {
                [Node::AtomToken(keyword), Node::AtomToken(token)]
                    if keyword == keyword::operator::REFERENCE =>
                {
                    (token, true)
                }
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
            Node::ScopeList(_) => todo!(),
        };

        let result = match token.as_str() {
            keyword::c_type::VOID => Type::Void { is_ptr },
            keyword::c_type::U8 => Type::Int {
                width: IntegerWidth::B8,
                signed: false,
                is_ptr,
            },
            keyword::c_type::U16 => Type::Int {
                width: IntegerWidth::B16,
                signed: false,
                is_ptr,
            },
            keyword::c_type::U32 => Type::Int {
                width: IntegerWidth::B32,
                signed: false,
                is_ptr,
            },
            keyword::c_type::U64 => Type::Int {
                width: IntegerWidth::B64,
                signed: false,
                is_ptr,
            },
            keyword::c_type::I8 => Type::Int {
                width: IntegerWidth::B8,
                signed: true,
                is_ptr,
            },
            keyword::c_type::I16 => Type::Int {
                width: IntegerWidth::B16,
                signed: true,
                is_ptr,
            },
            keyword::c_type::I32 => Type::Int {
                width: IntegerWidth::B32,
                signed: true,
                is_ptr,
            },
            keyword::c_type::I64 => Type::Int {
                width: IntegerWidth::B64,
                signed: true,
                is_ptr,
            },
            keyword::c_type::F32 => Type::Float {
                width: FloatWidth::B32,
                is_ptr,
            },
            keyword::c_type::F64 => Type::Float {
                width: FloatWidth::B64,
                is_ptr,
            },
            _ => Type::UserDefined {
                name: *token,
                is_ptr,
            },
        };

        Ok(result)
    }

    fn lower_to_statement(&self) -> Result<Statement> {
        if let Node::ScopeList(statements) = self {
            let statements = statements
                .iter()
                .map(|s| s.lower_to_statement())
                .collect::<Result<_>>()?;

            return Ok(Statement::Scope(statements));
        }

        let Node::List(list_slice) = self else {
            bail!("The given node isn't a list")
        };

        if list_slice.is_empty() {
            bail!("The list is empty.")
        }

        let [Node::AtomToken(keyword), keyword_body @ ..] = list_slice else {
            bail!(
                "Error while unpacking the list into a construct. \"{:?}\"",
                list_slice
            )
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
                let [
                    cond,
                    Node::ScopeList(true_path),
                    Node::ScopeList(false_path),
                ] = keyword_body
                else {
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
                let [cond, Node::ScopeList(body)] = keyword_body else {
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
            Node::ScopeList(_) => todo!(),
        };

        if let [Node::AtomToken(operation), members @ ..] = list
            && operation == keyword::c_type::INIT
        {
            match members[0] {
                Node::List(_) => {
                    let compound_literal: Vec<(Ustr, Expr)> = members
                        .iter()
                        .map(|list| {
                            let Node::List(list) = *list else { bail!("") };

                            match list {
                                [Node::AtomToken(name), value] => {
                                    Ok((*name, value.route_to_expr()?))
                                }
                                _ => todo!(),
                            }
                        })
                        .collect::<Result<_>>()?;

                    return Ok(Expr::StructInitialization(compound_literal));
                }
                Node::AtomToken(_) => {
                    let compound_literal = members
                        .iter()
                        .map(|expr| expr.route_to_expr())
                        .collect::<Result<_>>()?;

                    return Ok(Expr::CompoundLiteral(compound_literal));
                }
                Node::ScopeList(_) => todo!(),
            };
        }

        // Function call
        if let [
            Node::AtomToken(operation),
            Node::AtomToken(function),
            param_list @ ..,
        ] = list
            && operation == keyword::CALL
        {
            return self.lower_to_fn_call_expr(*function, param_list);
        }

        // Binary expression
        if let [Node::AtomToken(operation), first_operand, second_operand] = list {
            return self.lower_to_binary_expr(operation.as_str(), first_operand, second_operand);
        }

        // Unary expression
        if let [Node::AtomToken(operation), operand] = list {
            let operand = operand.route_to_expr()?;

            return self.lower_to_unary_expr(operation.as_str(), operand);
        }

        // If there is only 1 element and the transcompiler expected a expr, try to cast it to an expr
        if let [operand] = list {
            let operand = operand.route_to_expr()?;

            return self.lower_to_unary_expr(keyword::operator::CAST_TO_EXPR, operand);
        }

        unreachable!("{:?}", list)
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
        first: &Node<'a>,
        second: &Node<'a>,
    ) -> Result<Expr> {
        // let first = Box::new(first.route_to_expr()?);
        // let second = Box::new(second.route_to_expr()?);

        let op = match operation {
            keyword::operator::ADD => Expr::Addition(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::SUB => Expr::Subtraction(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::MUL => Expr::Multiplication(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::DIV => Expr::Division(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::MODULO => Expr::Modulo(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::AND => Expr::And(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::OR => Expr::Or(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::EQUAL_TO => Expr::EqualTo(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::NOT_EQUAL_TO => Expr::NotEqualTo(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::GREATER_THAN => Expr::GreaterThan(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::LESS_THAN => Expr::LessThan(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::GREATER_THAN_OR_EQUAL_TO => Expr::GreaterThanOrEqualTo(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::LESS_THAN_OR_EQUAL_TO => Expr::LessThanOrEqualTo(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::BITWISE_AND => Expr::BitwiseAnd(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::BITWISE_OR => Expr::BitwiseOr(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::BITWISE_XOR => Expr::BitwiseXor(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::BITWISE_SHIFT_LEFT => Expr::BitwiseShiftLeft(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::BITWISE_SHIFT_RIGHT => Expr::BitwiseShiftRight(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::ASSIGNMENT => Expr::Assignment(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::ADD_ASSIGN => Expr::AddAssign(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::SUB_ASSIGN => Expr::SubAssign(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::MUL_ASSIGN => Expr::MulAssign(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::DIV_ASSIGN => Expr::DivAssign(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::MOD_ASSIGN => Expr::ModAssign(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::B_AND_ASSIGN => Expr::BAndAssign(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::B_OR_ASSIGN => Expr::BOrAssign(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::XOR_ASSIGN => Expr::XorAssign(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::LEFT_SHIFT_ASSIGN => Expr::LeftShiftAssign(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::RIGHT_SHIFT_ASSIGN => Expr::RightShiftAssign(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::ACCESS_AT => Expr::AccessAt(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::MEMBER_ACCESS => Expr::MemberAccess(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            keyword::operator::CAST_TO => {
                Expr::CastTo(first.lower_to_type()?, Box::new(second.route_to_expr()?))
            }
            keyword::operator::CONCATENATION => Expr::Concatenation(
                Box::new(first.route_to_expr()?),
                Box::new(second.route_to_expr()?),
            ),
            _ => bail!("Unrecognized binary operator \"{}\"", operation),
        };

        Ok(op)
    }

    fn lower_to_unary_expr(&self, operation: &str, operand: Expr) -> Result<Expr> {
        let operand = Box::new(operand);
        let op = match operation {
            keyword::operator::REFERENCE => Expr::Reference(operand),
            keyword::operator::DEREFERENCE => Expr::Dereference(operand),
            keyword::operator::SIZE_OF => Expr::SizeOf(operand),
            keyword::operator::NOT => Expr::Not(operand),
            keyword::operator::BITWISE_NOT => Expr::BitwiseNot(operand),
            keyword::operator::CAST_TO_EXPR => Expr::CastToExpr(operand),
            _ => bail!("Unrecognized unary operator \"{}\"", operation),
        };

        Ok(op)
    }

    fn route_to_construct(&self, decl_list: &UstrMap<Declaration>) -> Result<Construct> {
        let Node::List(list_slice) = self else {
            bail!("construct format error")
        };

        let [Node::AtomToken(keyword), keyword_body @ ..] = list_slice else {
            bail!(
                "Error while unpacking the list into a construct. \"{:?}\"",
                list_slice
            )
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
            keyword::SYS_USE => self.lower_to_sys_use_construct(keyword_body),
            keyword::LINK => self.lower_to_link_construct(decl_list, keyword_body),
            keyword::STRUCT => {
                if let Node::List([_keyword, Node::AtomToken(name), body @ ..]) = self {
                    Node::lower_to_struct_construct(*name, body)
                } else {
                    bail!("Struct format error")
                }
            }
            keyword::ENUM => {
                if let Node::List([_keyword, Node::AtomToken(name), body @ ..]) = self {
                    Node::lower_to_enum_construct(*name, body)
                } else {
                    bail!("Enum format error")
                }
            }
            keyword::UNION => {
                if let Node::List([_keyword, Node::AtomToken(name), body @ ..]) = self {
                    Node::lower_to_union_construct(*name, body)
                } else {
                    bail!("Union format error")
                }
            }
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
        let Node::ScopeList(body) = body else {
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
                Node::List(list) | Node::ScopeList(list) => {
                    bail!("Expected a library's name but found \"{:?}\"", list)
                }
            })
            .collect::<Result<_>>()?;

        Ok(Construct::Use(lib_list))
    }

    fn lower_to_sys_use_construct(&self, lib_list: &[Node<'a>]) -> Result<Construct> {
        let lib_list: Vec<Ustr> = lib_list
            .iter()
            .map(|lib| match lib {
                Node::AtomToken(lib) => Ok(*lib),
                Node::List(list) | Node::ScopeList(list) => {
                    bail!("Expected a library's name but found \"{:?}\"", list)
                }
            })
            .collect::<Result<_>>()?;

        Ok(Construct::SysUse(lib_list))
    }

    fn lower_to_link_construct<'b>(
        &self,
        decl_list: &UstrMap<Declaration>,
        link_list: &[Node<'b>],
    ) -> Result<Construct> {
        let mut decl_list_data: Vec<Declaration> = Vec::new();

        for name in link_list {
            let Node::AtomToken(fn_name) = name else {
                bail!("Expected function name")
            };

            let Some(signature) = decl_list.get(fn_name) else {
                bail!("Object \"{}\" not found", fn_name)
            };

            decl_list_data.push(signature.clone());
        }

        Ok(Construct::Link(decl_list_data))
    }

    fn lower_to_struct_construct(name: Ustr, body: &[Node<'a>]) -> Result<Construct> {
        let body = body
            .iter()
            .map(|item| {
                let Node::List(list) = item else {
                    bail!(
                        "Expected a list of `(<name> <type>)` for struct member body: {:?}",
                        item
                    )
                };

                match list {
                    [Node::AtomToken(name), r#type] => Ok((*name, r#type.lower_to_type()?)),
                    _ => bail!("Item inside struct got a syntax error"),
                }
            })
            .collect::<Result<_>>()?;

        let result = Construct::Struct { name, body };

        Ok(result)
    }

    fn lower_to_enum_construct(name: Ustr, body: &[Node<'a>]) -> Result<Construct> {
        let body = body
            .iter()
            .map(|item| {
                let Node::List(list) = item else {
                    bail!(
                        "Expected a list of `(<name> <value>)` for enum body: {:?}",
                        item
                    )
                };

                match list {
                    [Node::AtomToken(name), Node::AtomToken(value)] => Ok((*name, Some(*value))),
                    [Node::AtomToken(name)] => Ok((*name, None)),
                    _ => bail!("Item inside enum got a syntax error"),
                }
            })
            .collect::<Result<_>>()?;

        let result = Construct::Enum { name, body };

        Ok(result)
    }

    fn lower_to_union_construct(name: Ustr, body: &[Node<'a>]) -> Result<Construct> {
        let body = body
            .iter()
            .map(|item| {
                let Node::List(list) = item else {
                    bail!(
                        "Expected a list of `(<name> <type>)` for union body: {:?}",
                        item
                    )
                };

                match list {
                    [Node::AtomToken(name), r#type] => Ok((*name, r#type.lower_to_type()?)),
                    _ => bail!("Item inside union got a syntax error"),
                }
            })
            .collect::<Result<_>>()?;

        let result = Construct::Union { name, body };

        Ok(result)
    }
}
