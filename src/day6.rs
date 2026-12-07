#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_imports)]
use std::collections::HashSet;

use regex;
pub fn part1() -> u32 {
    0
}

pub fn part2() -> u32 {
    0
}

struct Light<'a> {
    up: Option<&'a Light<'a>>,
    left: Option<&'a Light<'a>>,
    right: Option<&'a Light<'a>>,
    down: Option<&'a Light<'a>>,
}

fn find_middle<'a>(input: &'a Vec<Light<'a>>) -> &'a Light<'a> {
    &input[0]
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn name() {}
}
