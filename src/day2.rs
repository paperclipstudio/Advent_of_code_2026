use std::fs;

const LETTER_ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn mapping(a: &char) -> i32 {
    LETTER_ORDER
        .iter()
        .enumerate()
        .find(|(_, x)| *x == a)
        .unwrap_or((99, &'z'))
        .0
        .try_into()
        .unwrap()
}

fn distance(a: &char, b: &char) -> i32 {
    let mut distance = mapping(b) - mapping(a);
    if distance <= 0 {
        distance += LETTER_ORDER.len() as i32;
    }
    distance
}

pub fn solve_1() -> i32 {
    let input = fs::read_to_string("inputs/day2.txt").unwrap();
    total_distance(&input)
}

pub fn solve_2() -> i32 {
    // 6102 too high
    let input = fs::read_to_string("inputs/day2.txt").unwrap();
    max_distance(&input)
}

fn total_distance(input: &str) -> i32 {
    let chars = input.chars().collect::<Vec<_>>();
    ['r']
        .iter()
        .chain(chars.iter())
        .filter(|x| LETTER_ORDER.contains(x))
        .collect::<Vec<_>>()
        .windows(2)
        .map(|x| (x, distance(x[0], x[1])))
        //.inspect(|x| println!("{x:?}"))
        .map(|x| x.1)
        .sum()
}

fn fake_distance(a: char, b: char) -> usize {
    LETTER_ORDER.len() - if a != b { 1 } else { 0 }
}

fn max_distance(input: &str) -> i32 {
    //println!("Input {}", input);
    let mut letter = input.chars().collect::<Vec<_>>();
    letter.sort_by(|a, b| mapping(a).cmp(&mapping(b)));
    letter.insert(0, 'r');
    //println!("Input {:?}", letter);

    letter
        .windows(2)
        .map(|xs| fake_distance(xs[0], xs[1]))
        .sum::<usize>() as i32
}

#[cfg(test)]
mod test {
    /*
    use super::*;
    use crate::day2::total_distance;

    #[test]
    fn sample11() {
        let input: &str = "roygbv";
        assert_eq!(11, total_distance(input));
    }

    #[test]
    fn sample12() {
        let input: &str = "vbgyor";
        assert_eq!(30, total_distance(input));
    }

    #[test]
    fn sample13() {
        let input: &str = "vvvvvv";
        assert_eq!(35, total_distance(input));
    }

    #[test]
    fn sample24() {
        let input: &str = "rrrrooooyyyyggggbbbbvvvv";
        assert_eq!(138, max_distance(input));
    }

    #[test]
    fn sample21() {
        let input: &str = "vrvbvg";
        assert_eq!(33, max_distance(input));
    }

    #[test]
    fn sample22() {
        let input: &str = "groovyyoyo";
        assert_eq!(55, max_distance(input));
    }

    #[test]
    fn sample23() {
        let input: &str = "roygbvroygbvroygbv";
        assert_eq!(103, max_distance(input));
    }
    */
}
