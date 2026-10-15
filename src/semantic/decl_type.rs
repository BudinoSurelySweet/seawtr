use crate::ast::data_type::Type;
use ustr::Ustr;

#[derive(Debug, Clone)]
pub enum Declaration {
    Fn {
        name: Ustr,
        param_list: Vec<Type>,
        return_type: Type,
    },
    Enum {
        name: Ustr,
        body: Vec<(Ustr, Option<Ustr>)>,
    },
    Struct {
        name: Ustr,
        body: Vec<(Ustr, Type)>,
    },
    Union {
        name: Ustr,
        body: Vec<(Ustr, Type)>,
    },
}
