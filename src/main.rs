mod day1;
mod day2;
mod day3;

fn main() {
    println!("Hello, world {} {}", day1::solve_1(), day1::solve_2());
    println!("Hello, world {} {}", day2::solve_1(), day2::solve_2());
    println!("Hello, world {} {}", day3::part1(), day3::part2());
}
