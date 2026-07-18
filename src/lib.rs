use std::str::FromStr;

pub mod client;
pub mod server;

#[derive(Clone)]
pub struct BattleShip {
    turn: i32,
    a_winner: bool,
    num_hits: i32,
    guess_board: Vec<Vec<&'static str>>,
    ship_board: Vec<Vec<&'static str>>,
    ships: Vec<usize>,
}

pub struct CoordinateRange {
    row_start: usize,
    row_end: usize,
    column_start: usize,
    column_end: usize,
}

impl CoordinateRange {
    pub fn new(first_coord: &str, second_coord: &str) -> Result<Self, &'static str> {
        let Ok(row_start) = letter_to_num(&first_coord[0..1]) else {
            return Err("First coordinate must be in form <letter><number>");
        };
        let Ok(row_end) = letter_to_num(&second_coord[0..1]) else {
            return Err("Second coordinate must be in form <letter><number>");
        };
        let Ok(column_start) = first_coord[1..].parse::<usize>() else {
            return Err("First coordinate must be in form <letter><number>");
        };
        let Ok(column_end) = second_coord[1..].parse::<usize>() else {
            return Err("Second coordinate must be in form <letter><number>");
        };

        Ok(CoordinateRange {
            row_start,
            row_end,
            column_start,
            column_end,
        })
    }
}

impl FromStr for CoordinateRange {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let ascii_uppercase = s.to_ascii_uppercase();
        let coordinates: Vec<&str> = ascii_uppercase
            .trim()
            .split(&['-', ',', ':'][..])
            .map(|coord| coord.trim())
            .collect();
        if coordinates.len() != 2 {
            return Err("Two coordinates need to be provided\n");
        } else if coordinates[0].len() != 2 || coordinates[1].len() != 2 {
            return Err("Coordinates are of incorrect length\n");
        }

        CoordinateRange::new(coordinates[0], coordinates[1])
    }
}

pub struct CoordinatePoint {
    row: usize,
    column: usize,
}

impl CoordinatePoint {
    pub fn new(coordinate: &str) -> Result<Self, &'static str> {
        let Ok(row) = letter_to_num(&coordinate[0..1]) else {
            return Err("Coordinate must be in form <letter><number>");
        };
        let Ok(column) = coordinate[1..].parse::<usize>() else {
            return Err("Coordinate must be in form <letter><number>");
        };

        Ok(Self { row, column })
    }
}

impl FromStr for CoordinatePoint {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.to_ascii_uppercase();
        let s = s.trim();

        CoordinatePoint::new(s)
    }
}

impl Default for BattleShip {
    fn default() -> Self {
        Self::new()
    }
}

impl BattleShip {
    pub fn new() -> Self {
        let board: Vec<Vec<_>> = vec![vec!["-"; 10]; 10];
        Self {
            turn: 0,
            a_winner: false,
            num_hits: 0,
            guess_board: board.clone(),
            ship_board: board,
            ships: vec![2, 3, 3, 4, 5, 6],
        }
    }

    pub fn print_ship_board(&self) -> String {
        let mut result = String::from("  0 1 2 3 4 5 6 7 8 9\n");
        for i in 0..self.ship_board.len() {
            result = format!("{result}{} ", num_to_letter(&i).unwrap());
            for j in 0..self.ship_board[i].len() {
                result = format!("{result}{} ", self.ship_board[i][j]);
            }
            result = format!("{result}\n");
        }
        if !self.ships.is_empty() {
            result = format!("{result}Ships sizes available: ");
            for size in &self.ships {
                result = format!("{result}{size} ");
            }
        }
        result = format!("{result}\n");

        result
    }

    pub fn print_boards(&self) -> String {
        let mut result = String::from("  0 1 2 3 4 5 6 7 8 9    0 1 2 3 4 5 6 7 8 9\n");
        for i in 0..self.ship_board.len() {
            result = format!("{result}{} ", num_to_letter(&i).unwrap());
            for j in 0..self.ship_board[i].len() {
                result = format!("{result}{} ", self.guess_board[i][j]);
            }
            result = format!("{result}   ");
            for k in 0..self.ship_board[i].len() {
                result = format!("{result}{} ", self.ship_board[i][k]);
            }
            result = format!("{result}{}\n", num_to_letter(&i).unwrap());
        }
        result = format!("{result}X = hit\tO = miss           Your ships\n");

        result
    }

    fn place_ship(&mut self, coordinate: &CoordinateRange) -> Result<(), &'static str> {
        let (line, start, end) = if coordinate.row_start == coordinate.row_end {
            (
                &coordinate.row_start,
                &coordinate.column_start.min(coordinate.column_end),
                &coordinate.column_start.max(coordinate.column_end),
            )
        } else if coordinate.column_start == coordinate.column_end {
            (
                &coordinate.column_start,
                &coordinate.row_start.min(coordinate.row_end),
                &coordinate.row_end.max(coordinate.row_end),
            )
        } else {
            return Err("Ships cannot be placed diagonally");
        };

        for i in *start..=*end {
            if *line == coordinate.row_start {
                if self.ship_board[*line][i] == ">" || self.ship_board[*line][i] == "^" {
                    return Err("These spaces are already occupied");
                }
            } else {
                if self.ship_board[i][*line] == ">" || self.ship_board[i][*line] == "^" {
                    return Err("These spaces are already occupied");
                }
            }
        }

        if let Some(removed_index) = self
            .ships
            .iter()
            .position(|size| *size == end.abs_diff(*start) + 1)
        {
            self.ships.remove(removed_index);
        } else {
            return Err("You do not have this size ship to place");
        }

        for i in *start..=*end {
            if *line == coordinate.row_start {
                self.ship_board[*line][i] = ">";
            } else {
                self.ship_board[i][*line] = "^";
            }
        }
        Ok(())
    }

    pub fn guess(&mut self, other: &mut BattleShip, coordinate: &CoordinatePoint) {
        let row = coordinate.row;
        let column = coordinate.column;
        if self.is_hit(other, coordinate) {
            self.guess_board[row][column] = "X";
            other.ship_board[row][column] = "X";
            self.num_hits += 1;
        } else {
            self.guess_board[row][column] = "O";
            other.ship_board[row][column] = "O";
        }
        self.turn += 1;
    }

    fn is_hit(&self, other: &BattleShip, coordinate: &CoordinatePoint) -> bool {
        let (row, column) = (coordinate.row, coordinate.column);
        other.ship_board[row][column] == ">" || other.ship_board[row][column] == "^"
    }

    pub fn check_if_winner(&mut self) -> bool {
        if self.num_hits == 23 {
            self.a_winner = true;
            return true;
        }
        false
    }

    pub fn get_ships_left(&self) -> usize {
        self.ships.len()
    }

    pub fn turn(&self) -> i32 {
        self.turn
    }
}

fn num_to_letter(num: &usize) -> Result<&'static str, &'static str> {
    match num {
        0 => Ok("A"),
        1 => Ok("B"),
        2 => Ok("C"),
        3 => Ok("D"),
        4 => Ok("E"),
        5 => Ok("F"),
        6 => Ok("G"),
        7 => Ok("H"),
        8 => Ok("I"),
        9 => Ok("J"),
        _ => Err("Bad argument to num_to_letter()"),
    }
}

fn letter_to_num(str: &str) -> Result<usize, &'static str> {
    match str {
        "A" => Ok(0),
        "B" => Ok(1),
        "C" => Ok(2),
        "D" => Ok(3),
        "E" => Ok(4),
        "F" => Ok(5),
        "G" => Ok(6),
        "H" => Ok(7),
        "I" => Ok(8),
        "J" => Ok(9),
        _ => Err("Bad argument to letter_to_num()"),
    }
}
