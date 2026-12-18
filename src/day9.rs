#![allow(dead_code)]

pub fn part1() -> u32 {
    0
}
pub fn part2() -> u32 {
    0
}

enum Cell {
    Obst,
    Damage,
    Vert,
    Hor,
    DR,
    DL,
    UR,
    UL,
}

impl Cell {
    fn from_char(c: char) -> Cell {
        use Cell::*;
        match c {
            '#' => Obst,
            '.' => Damage,
            '|' => Vert,
            '-' => Hor,
            'F' => DR,
            '7' => DL,
            'L' => UR,
            'J' => UL,
            _ => panic!("Unknown {c}"),
        }
    }
    fn to_char(&self) -> char {
        use Cell::*;
        match self {
            Obst => '#',
            Damage => '.',
            Vert => '|',
            Hor => '-',
            DR => 'F',
            DL => '7',
            UR => 'L',
            UL => 'J',
        }
    }

    fn print_time(&self) -> u32 {
        use Cell::*;
        match self {
            Obst => panic!(),
            Damage => panic!(),
            Vert => 2,
            Hor => 3,
            DR => 5,
            DL => 7,
            UR => 11,
            UL => 13,
        }

    }
}

struct Grid {
    cells: Vec<Cell>,
    width: usize,
    height: usize,
}

impl Grid {
    fn parse(input: &str) -> Grid {
        let cells = input
            .chars()
            .filter(|c| *c != '\n')
            .map(Cell::from_char)
            .collect::<Vec<_>>();
        let width = input.chars().take_while(|c| *c != '\n').count();
        let height = input.lines().count();
        Grid {
            cells,
            width,
            height,
        }
    }

    fn at(&self, x: usize, y: usize) -> &Cell {
        self.cells.first().unwrap()
    }

    fn at_mut(&mut self, x: usize, y: usize) -> &mut Cell {
        self.cells.first_mut().unwrap()
    }

    fn fill_pass(mut grid: Grid) -> Grid {
        *grid.at_mut(3, 4) = Cell::Obst;
        grid
    }

    fn print(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                print!("{} ", self.at(x, y).to_char());
            }
            println!();
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn parse() {
        let sample: &str = "...#.
.....
F...F
L..7.
.....
...#.";

        let grid = Grid::parse(sample);
        assert_eq!(5, grid.width);
        assert_eq!(6, grid.height);
    }

    #[test]
    fn sample() {
        let sample: &str = "...#..
......
F...F.
L..7..
......
...#..";

        let grid = Grid::parse(sample);
        assert_eq!(6, grid.width);
        assert_eq!(6, grid.height);
    }
}
