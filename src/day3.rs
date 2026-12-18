use std::fs;

pub fn part1() -> u32 {
    let input = fs::read_to_string("inputs/day3.txt").unwrap();
    count_squares(&input)
}

pub fn part2() -> u32 {
    let input = fs::read_to_string("inputs/day3.txt").unwrap();
    // 6103 too height

    count_squares_2(&input)
}

fn count_squares(input: &str) -> u32 {
    let width = input.chars().take_while(|x| x != &'\n').count();
    let height = (input.chars().count() + 1) / (width + 1);
    let t = input
        .lines()
        .map(|line| {
            line.chars()
                .filter_map(|x| match x {
                    '#' => Some(true),
                    '.' => Some(false),
                    '\n' => None,
                    _ => panic!("{x}"),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .filter(|(x, y)| t[*y][*x])
        .flat_map(|(x, y)| (x + 1..width).map(move |x2| (x, y, x2)))
        .map(|(x, y, x2)| {
            let width = x2 - x;
            (x, y, x2, y + width)
        })
        .filter(|(_, _, x2, y2)| *x2 < width && *y2 < height)
        .filter(|(x, y, x2, y2)| t[*y2][*x] && t[*y][*x2] && t[*y2][*x2])
        .count() as u32
}

fn count_squares_2(input: &str) -> u32 {
    let width = input.chars().take_while(|x| x != &'\n').count();
    let height = (input.chars().count() + 1) / (width + 1);
    let t = input
        .lines()
        .map(|line| {
            line.chars()
                .filter_map(|x| match x {
                    '#' => Some(true),
                    '.' => Some(false),
                    '\n' => None,
                    _ => panic!("Unknow symbol |{x}|"),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .flat_map(|(x, y)| (y..height).map(move |y2| (x, y, y2)))
        .flat_map(|(x, y, y2)| (x + 1..width).map(move |x2| (x, y, x2, y2)))
        .filter(|(x, y, x2, y2)| t[*y][*x] && t[*y2][*x2])
        .filter_map(|(x, y, x2, y2)| {
            let x_diff = x2 - x;
            let y_diff = y2 - y;

            Some((
                (x, y),
                (x2, y2),
                (x.checked_sub(y_diff)?, y + x_diff),
                (x2.checked_sub(y_diff)?, y2 + x_diff),
            ))
        })
        .filter(|(_, (x2, y2), _, _)| *x2 < width && *y2 < height)
        .filter(|(_, _, (x2, y2), _)| *x2 < width && *y2 < height)
        .filter(|(_, _, _, (x2, y2))| *x2 < width && *y2 < height)
        .filter(|(_, (x, y), _, _)| t[*y][*x])
        .filter(|(_, _, (x, y), _)| t[*y][*x])
        .filter(|(_, _, _, (x, y))| t[*y][*x])
        .count() as u32
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn one1() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(1, count_squares(input))
    }
    #[test]
    fn one2() {
        let input = ".#..#
.....
.....
.#..#
.....";
        assert_eq!(1, count_squares(input))
    }

    #[test]
    fn one3() {
        let input = ".....
.....
.##..
.##..
.....";
        assert_eq!(1, count_squares(input))
    }
    #[test]
    fn one4() {
        let input = ".....
#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(1, count_squares(input))
    }
    #[test]
    fn five1() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(5, count_squares(input))
    }

    #[test]
    fn threezero() {
        let input = "#####
#####
#####
#####
#####";
        assert_eq!(30, count_squares(input))
    }

    #[test]
    fn name() {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(6, count_squares_2(input));
    }
}
