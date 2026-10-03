use crate::ast::data_type::Node;
use ustr::ustr;

impl<'a> Node<'a> {
    pub fn print_tree(node: &Node, prefix: &str, is_last: bool, is_root: bool) {
        if !is_root {
            let branch = if is_last { "└── " } else { "├── " };
            print!("{}{}", prefix, branch);
        }

        match node {
            Node::AtomToken(sym) => println!("\"{}\"", sym),
            Node::List(children) => {
                println!("*");

                let child_prefix = if is_root {
                    prefix.to_string()
                } else {
                    format!("{}{}", prefix, if is_last { "    " } else { "│   " })
                };

                let len = children.len();
                for (i, child) in children.iter().enumerate() {
                    let child_is_last = i == len - 1;

                    Self::print_tree(child, &child_prefix, child_is_last, false);
                }
            }
        }
    }

    pub fn print(&self) {
        Self::print_tree(self, "", true, true)
    }
}

impl<'a> From<&str> for Node<'a> {
    fn from(value: &str) -> Self {
        let token = ustr(value);

        Self::AtomToken(token)
    }
}

impl<'a> From<&'a mut [Node<'a>]> for Node<'a> {
    fn from(value: &'a mut [Node<'a>]) -> Self {
        Self::List(value)
    }
}
