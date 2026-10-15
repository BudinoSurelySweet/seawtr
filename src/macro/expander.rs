use crate::{
    ast::data_type::{Node, PreMacroNode},
    keyword,
};
use anyhow::{Result, bail};
use bumpalo::Bump;
use ustr::{Ustr, UstrMap};

#[derive(Debug)]
pub struct Macro<'a> {
    pub name: Ustr,
    pub cases: Vec<(&'a PreMacroNode<'a>, &'a PreMacroNode<'a>)>,
}

pub trait MacroExpander<'a> {
    fn extract_macros(&self) -> Result<UstrMap<Macro<'a>>>;

    fn extract_variables(
        &'a self,
        pattern: &PreMacroNode,
        variables: &mut UstrMap<&'a PreMacroNode<'a>>,
    ) -> bool;

    fn substitute_variables(
        &self,
        arena: &'a Bump,
        variables: &mut UstrMap<&'a PreMacroNode<'a>>,
    ) -> Result<PreMacroNode<'a>>;

    fn expand_macros(&self, arena: &'a Bump, macros: &UstrMap<Macro<'a>>) -> Result<Node<'a>>;
}

impl<'a> MacroExpander<'a> for PreMacroNode<'a> {
    /// This function expect the node to be a list of modules.
    fn extract_macros(&self) -> Result<UstrMap<Macro<'a>>> {
        let PreMacroNode::List(module_list) = *self else {
            bail!("Expected a module list but found a single element.")
        };

        let mut macro_list = UstrMap::default();

        for module in module_list {
            let PreMacroNode::List(construct_list) = *module else {
                bail!("Expected a construct list but found a single element.")
            };

            for construct in construct_list {
                if let PreMacroNode::List(
                    [
                        PreMacroNode::AtomToken(keyword),
                        PreMacroNode::AtomToken(macro_name),
                        cases @ ..,
                    ],
                ) = *construct
                    && keyword == keyword::MACRO
                {
                    let mut r#macro = Macro {
                        name: *macro_name,
                        cases: Vec::default(),
                    };

                    for case in cases {
                        let PreMacroNode::List([pattern, target]) = case else {
                            bail!(
                                "Expected a list of 2 elements for macro's arm. Found {:?}",
                                case
                            )
                        };

                        r#macro.cases.push((pattern, target));
                    }

                    macro_list.insert(*macro_name, r#macro);
                }
            }
        }

        Ok(macro_list)
    }

    /// This function expect to be called from the macro's body, without the macro's name.
    fn extract_variables(
        &'a self,
        pattern: &PreMacroNode,
        variables: &mut UstrMap<&'a PreMacroNode<'a>>,
    ) -> bool {
        type N<'a> = PreMacroNode<'a>;

        let result = match (self, pattern) {
            // Case A: The pattern capture all nodes (`self`) as variable.
            (_, N::AtomToken(pattern))
                if pattern.starts_with(keyword::PATTERN_BOOKMARK)
                    || pattern.starts_with(keyword::EXPAND_PATTERN) =>
            {
                variables.insert(*pattern, self);
                true
            }

            // Case B: The pattern is an hard token, node needs to be equal to the pattern to return true.
            (N::AtomToken(node), N::AtomToken(pattern)) => node == pattern,

            // Case C: Pattern and node are list, check if they are equals.
            (N::List(nodes), N::List(patterns)) | (N::MacroList(nodes), N::MacroList(patterns)) => {
                if nodes.len() != patterns.len() {
                    false
                } else {
                    nodes
                        .iter()
                        .zip(patterns.iter())
                        .all(|(n, p)| n.extract_variables(p, variables))
                }
            }

            // Case D: They aren't equal.
            _ => false,
        };

        if !result {
            variables.clear();
        }

        result
    }

    fn substitute_variables(
        &self,
        arena: &'a Bump,
        variables: &mut UstrMap<&'a PreMacroNode<'a>>,
    ) -> Result<PreMacroNode<'a>> {
        match self {
            PreMacroNode::AtomToken(token) if token.starts_with(keyword::PATTERN_BOOKMARK) => {
                let Some(node) = variables.get(token) else {
                    bail!("Variables \"{}\" was not assigned", token)
                };

                Ok((*node).clone())
            }
            PreMacroNode::AtomToken(token) if token.starts_with(keyword::EXPAND_PATTERN) => {
                todo!()

                // let Some(PreMacroNode::List(nodes)) = variables.get(token) else {
                //     bail!("")
                // };
            }
            PreMacroNode::AtomToken(token) => Ok(PreMacroNode::AtomToken(*token)),
            PreMacroNode::List(nodes) => {
                let mut node_list = Vec::with_capacity(nodes.len());

                for node in *nodes {
                    node_list.push(node.substitute_variables(arena, variables)?);
                }

                let node_list = arena.alloc_slice_fill_iter(node_list);

                Ok(PreMacroNode::List(node_list))
            }
            PreMacroNode::MacroList(nodes) => {
                let mut node_list = Vec::with_capacity(nodes.len());

                for node in *nodes {
                    node_list.push(node.substitute_variables(arena, variables)?);
                }

                let node_list = arena.alloc_slice_fill_iter(node_list);

                Ok(PreMacroNode::MacroList(node_list))
            }
            PreMacroNode::ScopeList(nodes) => {
                let mut node_list = Vec::with_capacity(nodes.len());

                for node in *nodes {
                    node_list.push(node.substitute_variables(arena, variables)?);
                }

                let node_list = arena.alloc_slice_fill_iter(node_list);

                Ok(PreMacroNode::ScopeList(node_list))
            }
        }
    }

    /// This function expect the node to be a list of modules
    fn expand_macros(&self, arena: &'a Bump, macros: &UstrMap<Macro<'a>>) -> Result<Node<'a>> {
        let object_list = match *self {
            PreMacroNode::List(nodes) => nodes,
            PreMacroNode::ScopeList(nodes) => nodes,
            _ => {
                bail!("Expected a list but found something else.")
            }
        };

        let mut node_list = Vec::new();

        for object in object_list {
            match object {
                // It removes the macro definition from the file
                PreMacroNode::List([PreMacroNode::AtomToken(token), _rest @ ..])
                    if token.as_str().contains(keyword::MACRO) =>
                {
                    continue;
                }

                // It expands the macros from the list
                PreMacroNode::List(_) => node_list.push(object.expand_macros(arena, macros)?),

                // Preserve the node
                PreMacroNode::AtomToken(node) => node_list.push(Node::AtomToken(*node)),

                PreMacroNode::MacroList(elements) => {
                    let (macro_name, macro_body_slice) = match elements {
                        [PreMacroNode::AtomToken(name), body @ ..] => (name, body),
                        _ => bail!("Invalid macro invocation format"),
                    };

                    let Some(r#macro) = macros.get(macro_name) else {
                        bail!("Macro \"{}\" doesn't exist", macro_name)
                    };

                    let macro_body = arena.alloc(PreMacroNode::List(macro_body_slice));
                    let mut variables = UstrMap::default();
                    let mut expanded_node = None;

                    for (pattern, result) in &r#macro.cases {
                        variables.clear();

                        if macro_body.extract_variables(pattern, &mut variables) {
                            let substituted_pre_macro =
                                result.substitute_variables(arena, &mut variables)?;

                            // It expands sub-macros
                            expanded_node =
                                Some(substituted_pre_macro.expand_macros(arena, macros)?);

                            break;
                        }
                    }

                    let Some(final_node) = expanded_node else {
                        bail!(
                            "No matching pattern found for macro \"{}\" with given arguments",
                            macro_name
                        );
                    };

                    if let Node::List(children) = final_node {
                        // Itera sulla slice e clona (copia i puntatori) nodo per nodo
                        node_list.extend(children.iter().cloned());
                    } else {
                        node_list.push(final_node);
                    }
                }
                PreMacroNode::ScopeList(_) => node_list.push(object.expand_macros(arena, macros)?),
            };
        }

        let allocated_slice = arena.alloc_slice_fill_iter(node_list);

        match self {
            PreMacroNode::List(_) => Ok(Node::List(allocated_slice)),
            PreMacroNode::ScopeList(_) => Ok(Node::ScopeList(allocated_slice)),
            _ => unreachable!(),
        }
    }
}
