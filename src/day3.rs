use std::fs;

pub fn part1() -> u32 {
    let input = fs::read_to_string("src/day3.txt").unwrap();
    return count_squares(&input);
}

pub fn part2() -> u32 {
    return 0;
}

fn count_squares(input: &str) -> u32 {
    //println!("{input}");
    let width = input.chars().take_while(|x| x != &'\n').count();
    let height = (input.chars().count() + 1) / (width + 1);
    //println!("{width} {height}");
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
    assert_eq!(t.len(), height);
    assert_eq!(t[0].len(), width);

    let mut total = 0;
    for y in 0..height {
        for x in 0..width {
            if t[y][x] {
                for x2 in x + 1..width {
                    if t[y][x2] {
                        let little_width = x2 - x;
                        if t.len() <= y + little_width {
                            continue;
                        }
                        if t[y + little_width][x] && t[y + little_width][x2] {
                            //                        println!("{y} {x} {x2}");
                            total += 1;
                        }
                    }
                }
            }
        }
    }

    return total;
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
}
