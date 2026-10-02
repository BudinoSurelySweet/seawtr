pub struct ErrorData {
    _name: String,
    _description: String,
}

pub enum Error {
    E0001,
}

impl Error {
    fn _get_data(&self) -> ErrorData {
        todo!()
    }
}
