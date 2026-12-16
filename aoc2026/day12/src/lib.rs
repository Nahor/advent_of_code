pub mod parse;
pub mod part1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Wall,
    Floor,
}

impl Cell {
    pub fn to_char(&self) -> char {
        match self {
            Cell::Wall => '█',
            Cell::Floor => '·',
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct Room {
    pub name: char,
    pub recursive: Vec<Vec<char>>,
    pub mundane: Vec<Vec<Cell>>,

    // Assumes square rooms (use `i64`, to match `I64Vec2`)
    pub size: i64,
}

impl Room {
    pub fn mundane_to_string(&self) -> String {
        let size = self.size as usize;
        let mut str = String::with_capacity(size * (size + 1));

        self.mundane.iter().for_each(|row| {
            row.iter().for_each(|cell| {
                str.push(cell.to_char());
            });
            str.push('\n');
        });

        str
    }
    pub fn print_mundane(&self) {
        println!("{}", self.mundane_to_string());
    }
}
