use crate::{
    ast::data_type::{FnSignature, Node, Type},
    keyword,
    semantic::lowerer::Lowerer,
};
use anyhow::{Result, bail};
use ustr::UstrMap;

pub trait FnSignGen {
    fn generate_signature_list(&self) -> Result<UstrMap<FnSignature>>;
}

impl<'a> FnSignGen for Node<'a> {
    fn generate_signature_list(&self) -> Result<UstrMap<FnSignature>> {
        let Node::List(list) = *self else {
            bail!("Can't generate the signature list because the node isn't a list.")
        };

        let mut fn_signatures = UstrMap::default();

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
                let Node::List(
                    [
                        Node::AtomToken(_keyword),
                        Node::AtomToken(name),
                        Node::List(raw_param_list),
                        return_type,
                        _body,
                    ],
                ) = *construct
                else {
                    continue;
                };

                let param_list: Vec<Type> = raw_param_list
                    .iter()
                    .map(|param| {
                        let Node::List(item_list) = param else {
                            bail!(
                                "Expected a list rappresenting a paramenter like `(<name> <type>)`"
                            )
                        };

                        let [Node::AtomToken(_), param_type] = *item_list else {
                            bail!("Expected a paramenter formatted like `(<name> <type>)`")
                        };

                        param_type.lower_to_type()
                    })
                    .collect::<Result<_>>()?;

                let signature = FnSignature {
                    name: *name,
                    param_list,
                    return_type: return_type.lower_to_type()?,
                };

                if fn_signatures.contains_key(name) {
                    bail!("There are multiple definition of the function \"{}\"", name)
                }

                fn_signatures.insert(*name, signature);
            }
        }

        Ok(fn_signatures)
    }
}
