use crate::ast::data_type::PreMacroNode;
use anyhow::Result;
use bumpalo::Bump;
use ustr::ustr;

trait SplitConserveDiscard {
    fn split_conserve_discard(&self, keep: &[char], discard: &[char]) -> Vec<&str>;
}

pub trait StrToIr {
    fn to_ir<'a>(&'a self, arena: &'a Bump) -> Result<PreMacroNode<'a>>;
}

impl SplitConserveDiscard for str {
    fn split_conserve_discard(&self, keep: &[char], discard: &[char]) -> Vec<&str> {
        let mut result = Vec::new();
        let mut in_string = false;
        let mut escaped = false;
        let mut token_start: Option<usize> = None;

        for (idx, c) in self.char_indices() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    in_string = false;
                }
                continue;
            }

            if c == '"' {
                in_string = true;
                if token_start.is_none() {
                    token_start = Some(idx);
                }
                continue;
            }

            if keep.contains(&c) {
                if let Some(start) = token_start {
                    result.push(&self[start..idx]);
                    token_start = None;
                }
                result.push(&self[idx..idx + c.len_utf8()]);
            } else if discard.contains(&c) {
                if let Some(start) = token_start {
                    result.push(&self[start..idx]);
                    token_start = None;
                }
            } else {
                if token_start.is_none() {
                    token_start = Some(idx);
                }
            }
        }

        if let Some(start) = token_start {
            result.push(&self[start..]);
        }

        result
    }
}

impl StrToIr for str {
    fn to_ir<'a>(&'a self, arena: &'a Bump) -> Result<PreMacroNode<'a>> {
        let sanatized_ir =
            self.split_conserve_discard(&['(', ')', '[', ']', '{', '}'], &[' ', '\n', '\t']);
        let mut scope_stack = vec![Vec::new()];

        for pre_node in sanatized_ir {
            match pre_node {
                _ if pre_node == "(" => {
                    scope_stack.push(Vec::new());
                }
                _ if pre_node == ")" => {
                    if let Some(old_last) = scope_stack.pop()
                        && let Some(new_last) = scope_stack.last_mut()
                    {
                        let slice = arena.alloc_slice_fill_iter(old_last);
                        new_last.push(PreMacroNode::List(slice));
                    }
                }
                _ if pre_node == "[" => {
                    scope_stack.push(Vec::new());
                }
                _ if pre_node == "]" => {
                    if let Some(old_last) = scope_stack.pop()
                        && let Some(new_last) = scope_stack.last_mut()
                    {
                        let slice = arena.alloc_slice_fill_iter(old_last);
                        new_last.push(PreMacroNode::MacroList(slice));
                    }
                }
                _ if pre_node == "{" => {
                    scope_stack.push(Vec::new());
                }
                _ if pre_node == "}" => {
                    if let Some(old_last) = scope_stack.pop()
                        && let Some(new_last) = scope_stack.last_mut()
                    {
                        let slice = arena.alloc_slice_fill_iter(old_last);
                        new_last.push(PreMacroNode::ScopeList(slice));
                    }
                }
                _ => {
                    if let Some(last) = scope_stack.last_mut() {
                        last.push(PreMacroNode::AtomToken(ustr(pre_node)));
                    }
                }
            }
        }

        let node_list = scope_stack.pop().unwrap_or_default();
        let node_list = arena.alloc_slice_fill_iter(node_list);

        let module = PreMacroNode::List(node_list);

        Ok(module)
    }
}
