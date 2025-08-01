#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub column: u32,
}

impl Position {
    pub fn new(column: u32) -> Self {
        Position { column }
    }
    pub fn new_test() -> Self {
        Position {
            column: 0,
        }
    }
}