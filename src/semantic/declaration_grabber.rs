use crate::{
    ast::data_type::{Node, Type},
    keyword,
    semantic::{decl_type::Declaration, lowerer::Lowerer},
};
use anyhow::{Result, bail};
use ustr::{Ustr, UstrMap};

pub trait DeclarationGrabber<'a> {
    fn grab_declaration_list(&self) -> Result<UstrMap<Declaration>>;

    fn grab_function(
        name: Ustr,
        param_list: &[Node<'a>],
        return_type: &Node<'a>,
    ) -> Result<Declaration>;

    fn grab_enum(name: Ustr, body: &[Node<'a>]) -> Result<Declaration>;

    fn grab_struct(name: Ustr, body: &[Node<'a>]) -> Result<Declaration>;

    fn grab_union(name: Ustr, body: &[Node<'a>]) -> Result<Declaration>;
}

impl<'a> DeclarationGrabber<'a> for Node<'a> {
    fn grab_declaration_list(&self) -> Result<UstrMap<Declaration>> {
        let Node::List(list) = *self else {
            bail!("Can't generate the signature list because the node isn't a list.")
        };

        let mut declaration_map = UstrMap::default();

        for node in list {
            let Node::List(
                [
                    Node::AtomToken(token),
                    Node::AtomToken(_mod_name),
                    body @ ..,
                ],
            ) = *node
            else {
                bail!("Expected a list of modules but found something that isn't a module")
            };

            if token != keyword::MOD {
                bail!("Expected a list of modules but found something that isn't a module")
            }

            for construct in body {
                let Node::List([Node::AtomToken(keyword), body @ ..]) = *construct else {
                    continue;
                };

                let (name, decl) = match keyword.as_str() {
                    keyword::FN => match body {
                        [
                            Node::AtomToken(name),
                            Node::List(param_list),
                            return_type,
                            _body,
                        ] => {
                            if declaration_map.contains_key(name) {
                                bail!("There are multiple definition of \"{}\"", name)
                            }

                            (*name, Node::grab_function(*name, param_list, return_type)?)
                        }
                        _ => continue,
                    },
                    keyword::ENUM => match body {
                        [Node::AtomToken(name), body @ ..] => {
                            if declaration_map.contains_key(name) {
                                bail!("There are multiple declaration of \"{}\"", name)
                            }

                            let e = Node::grab_enum(*name, body)?;

                            (*name, e)
                        }
                        _ => continue,
                    },
                    keyword::STRUCT => match body {
                        [Node::AtomToken(name), body @ ..] => {
                            if declaration_map.contains_key(name) {
                                bail!("There are multiple declaration of \"{}\"", name)
                            }

                            let e = Node::grab_struct(*name, body)?;

                            (*name, e)
                        }
                        _ => continue,
                    },
                    keyword::UNION => match body {
                        [Node::AtomToken(name), body @ ..] => {
                            if declaration_map.contains_key(name) {
                                bail!("There are multiple declaration of \"{}\"", name)
                            }

                            let e = Node::grab_union(*name, body)?;

                            (*name, e)
                        }
                        _ => continue,
                    },
                    _ => continue,
                };

                declaration_map.insert(name, decl);
            }
        }

        Ok(declaration_map)
    }

    fn grab_function(
        name: Ustr,
        param_list: &[Node<'a>],
        return_type: &Node<'a>,
    ) -> Result<Declaration> {
        let param_list: Vec<Type> = param_list
            .iter()
            .map(|param| {
                let Node::List(item_list) = param else {
                    bail!("Expected a list rappresenting a paramenter like `(<name> <type>)`")
                };

                let [Node::AtomToken(_), param_type] = *item_list else {
                    bail!("Expected a paramenter formatted like `(<name> <type>)`")
                };

                param_type.lower_to_type()
            })
            .collect::<Result<_>>()?;

        let signature = Declaration::Fn {
            name,
            param_list,
            return_type: return_type.lower_to_type()?,
        };

        Ok(signature)
    }

    fn grab_enum(name: Ustr, body: &[Node<'a>]) -> Result<Declaration> {
        let body: Vec<(Ustr, Option<Ustr>)> = body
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

        let decl = Declaration::Enum { name, body };

        Ok(decl)
    }

    fn grab_struct(name: Ustr, body: &[Node<'a>]) -> Result<Declaration> {
        let body: Vec<(Ustr, Type)> = body
            .iter()
            .map(|item| {
                let Node::List(list) = item else {
                    bail!(
                        "Expected a list of `(<name> <type>)` for struct body: {:?}",
                        item
                    )
                };

                match list {
                    [Node::AtomToken(name), r#type] => Ok((*name, r#type.lower_to_type()?)),
                    _ => bail!("Item inside struct got a syntax error"),
                }
            })
            .collect::<Result<_>>()?;

        let decl = Declaration::Struct { name, body };

        Ok(decl)
    }

    fn grab_union(name: Ustr, body: &[Node<'a>]) -> Result<Declaration> {
        let body: Vec<(Ustr, Type)> = body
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

        let decl = Declaration::Union { name, body };

        Ok(decl)
    }
}
