#![allow(dead_code)]
#![allow(unused_variables)]
use std::collections::HashSet;

use regex;
pub fn part1() -> u32 {
    let input = "[oct] [bksp] [6] [*9] [1->9] [/3] [*7] [0->9] [3]"
        .split(' ')
        .map(Button::parse)
        .collect::<Vec<_>>();
    let t = (0..999)
        .map(|x| [x / 64 % 9, x / 9 % 9, x % 9])
        .map(|xs| xs.map(|x| input[x]))
        .map(|xs| xs[2].apply(xs[1].apply(xs[0].apply(0))))
        .inspect(|x| {
            // dbg!(x);
        })
        .collect::<HashSet<_>>();
    dbg!(&t);
    t.len() as u32
}

pub fn part2() -> u32 {
    0
}

#[derive(PartialEq, Debug, Copy, Clone)]
enum Button {
    Num(u8),
    Mul(u8),
    Div(u8),
    Rep(u32, u32),
    Oct,
    Bksp,
}

impl Button {
    fn parse(button: &str) -> Button {
        let num = regex::Regex::new(r"^\[(\d)\]$").unwrap();
        let div = regex::Regex::new(r"^\[\/(\d)\]$").unwrap();
        let mul = regex::Regex::new(r"^\[\*(\d)\]$").unwrap();
        let rep = regex::Regex::new(r"^\[(\d)->(\d)\]$").unwrap();
        let oct = regex::Regex::new(r"^\[oct\]$").unwrap();
        let bksp = regex::Regex::new(r"^\[bksp\]$").unwrap();
        //dbg!(button);
        if let Some(num_str) = num.captures(button) {
            return Button::Num(
                num_str
                    .get(1)
                    .expect("is a match")
                    .as_str()
                    .parse()
                    .unwrap(),
            );
        }
        if let Some(div_str) = div.captures(button) {
            return Button::Div(
                div_str
                    .get(1)
                    .expect("Is a match")
                    .as_str()
                    .parse()
                    .unwrap(),
            );
        }

        if let Some(mul_str) = mul.captures(button) {
            return Button::Div(
                mul_str
                    .get(1)
                    .expect("Is a match")
                    .as_str()
                    .parse()
                    .unwrap(),
            );
        }

        if let Some(rep_str) = rep.captures(button) {
            dbg!(&rep_str);
            return Button::Rep(
                rep_str
                    .get(1)
                    .expect("Is a match")
                    .as_str()
                    .parse()
                    .unwrap(),
                rep_str
                    .get(2)
                    .expect("Is a match")
                    .as_str()
                    .parse()
                    .unwrap(),
            );
        }

        if oct.is_match(button) {
            return Button::Oct;
        }
        if bksp.is_match(button) {
            return Button::Bksp;
        }
        panic!("No match on {button}");
    }

    fn apply(&self, value: u32) -> u32 {
        match self {
            Button::Num(x) => value * 10 + *x as u32,
            Button::Mul(x) => value * *x as u32,
            Button::Div(x) => value / *x as u32,
            Button::Rep(from, to) => {
                if value == 0 {
                    if *from == 0 {
                        return *to;
                    } else {
                        return 0;
                    }
                }
                let mut result = vec![];
                let mut left = value;
                while left > 0 {
                    result.push(left % 10);
                    left /= 10;
                }
                result.reverse();
                result
                    .iter()
                    .map(|x| if *x == *from { *to } else { *x })
                    .reduce(|acc, x| acc * 10 + x)
                    .unwrap_or(0)
            }

            Button::Oct => {
                let mut result = vec![];
                let mut left = value;
                while left > 0 {
                    result.push(left % 8);
                    left /= 8;
                }
                result.reverse();
                result
                    .iter()
                    .map(|x| *x)
                    .reduce(|acc, x| acc * 10 + x)
                    .unwrap_or(0)
            }
            Button::Bksp => value / 10,
        }
    }
}
/*
[A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
[*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
[/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
[A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
[oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
[bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.
*/
fn total(input: &str) -> u32 {
    420
}

fn values(input: &str) -> Vec<u32> {
    vec![420]
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn name() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        //        assert_eq!(4268, total(input))
    }

    #[test]
    fn name2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let valid_values = vec![
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
        ];

        //       assert_eq!(valid_values, values(input))
    }
    #[test]
    fn buttons_parse() {
        assert_eq!(Button::Num(5), Button::parse("[5]"));
        assert_eq!(Button::Div(6), Button::parse("[/6]"));
        assert_eq!(Button::Rep(1, 2), Button::parse("[1->2]"));
        assert_eq!(Button::Oct, Button::parse("[oct]"));
        assert_eq!(Button::Bksp, Button::parse("[bksp]"));
    }

    #[test]
    fn buttons_apply() {
        assert_eq!(5, Button::Num(5).apply(0));
        assert_eq!(55, Button::Num(5).apply(5));
        assert_eq!(2, Button::Div(5).apply(10));
        assert_eq!(2, Button::Div(5).apply(13));
        assert_eq!(3, Button::Div(3).apply(10));
        assert_eq!(242, Button::Rep(5, 2).apply(545));
        assert_eq!(234, Button::Rep(5, 4).apply(235));
        assert_eq!(173, Button::Oct.apply(123));
        assert_eq!(255, Button::Oct.apply(173));
        assert_eq!(1234, Button::Bksp.apply(12345));
        assert_eq!(123, Button::Bksp.apply(1234));
        assert_eq!(12, Button::Bksp.apply(123));
    }

    #[test]
    fn buttons_apply_zero() {
        assert_eq!(5, Button::Num(5).apply(0));
        assert_eq!(0, Button::Div(5).apply(0));
        assert_eq!(0, Button::Div(5).apply(0));
        assert_eq!(2, Button::Rep(0, 2).apply(0));
        assert_eq!(4, Button::Rep(0, 4).apply(0));
        assert_eq!(0, Button::Oct.apply(0));
        assert_eq!(0, Button::Bksp.apply(0));
    }
}
