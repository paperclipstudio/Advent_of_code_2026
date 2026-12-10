pub fn part1() -> String {
    let input = Puzzle {
        seed: "rhkgtncq",
        start: 1320,
        length: 16,
    };
    let result = solve2(&input);
    println!("{}", solve(&input));
    result
}
pub fn part2() -> String {
    let input = Puzzle {
        seed: "rhkgtncq",
        start: 1320 + 100_000_000_000_000,
        length: 16,
    };
    let result = solve2(&input);
    //println!("{}", &result);
    result
}

struct Puzzle {
    seed: &'static str,
    start: usize,
    length: usize,
}
impl Puzzle {
    fn end(&self) -> usize {
        self.start + self.length
    }
}

fn solve(input: &Puzzle) -> String {
    let mut result = String::from(input.seed);
    result.reserve(input.end());

    let mut index = input.seed.len();
    let mut iter: usize = 1;
    while index < input.end() {
        (0..iter).for_each(|x| {
            let next = result.as_str().chars().nth(iter * 2 - x - 2).unwrap();
            result.push(next);
        });
        index += 1;
        //println!("{}", result);
        iter += 1;
    }
    result[input.start - 1..input.end() - 1].to_string()
}

fn char_at(puzzle: &Puzzle, index: usize) -> char {
    if index < puzzle.seed.len() {
        return puzzle.seed.chars().nth(index).unwrap();
    }
    let index_from_start = index - puzzle.seed.len();
    let iter = ((1 + 8 * index_from_start).isqrt() - 1) / 2;
    let iter_append_start = (iter.pow(2) + iter) / 2 + puzzle.seed.len();
    let iter_from_start = index - iter_append_start;
    //dbg!(index, iter, iter_append_start, iter_from_start);
    let from = iter + iter - iter_from_start;
    char_at(puzzle, from)
}

fn solve2(input: &Puzzle) -> String {
    (0..input.length)
        .map(|i| (&input, i + input.start - 1))
        .map(|(puzzle, index)| char_at(puzzle, index))
        .collect::<String>()
}

#[cfg(test)]
mod test {
    use crate::day8::Puzzle;

    #[test]
    fn sample() {
        let input = Puzzle {
            seed: "abcde",
            start: 60,
            length: 8,
        };

        assert_eq!("dceacbed", super::solve(&input));
    }

    #[test]
    fn begin1() {
        let input = Puzzle {
            seed: "abcde",
            start: 6,
            length: 1,
        };

        assert_eq!("a", super::solve2(&input));
    }

    #[test]
    fn begin2() {
        let input = Puzzle {
            seed: "abcde",
            start: 1,
            length: 8,
        };

        assert_eq!("abcdeacb", super::solve2(&input));
    }

    #[test]
    fn begin5() {
        let input = Puzzle {
            seed: "abcde",
            start: 6,
            length: 3,
        };

        assert_eq!("acb", super::solve2(&input));
    }
    #[test]
    fn begin3() {
        let input = Puzzle {
            seed: "abcde",
            start: 6,
            length: 6,
        };

        assert_eq!("acbedc", super::solve2(&input));
    }

    #[test]
    fn starting_string() {
        let input = Puzzle {
            seed: "abcde",
            start: 1,
            length: 5,
        };
        assert_eq!("abcde", super::solve2(&input));
    }
}
