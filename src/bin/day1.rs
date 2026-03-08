use std::fs::read_to_string;
use std::str::Chars;

#[derive(Debug, PartialEq, Eq)]
enum Direction {
    L,
    R,
}

impl From<char> for Direction {
    fn from(s: char) -> Self {
        match s {
            'L' => Direction::L,
            'R' => Direction::R,
            _ => panic!("Unknown direction: {}", s),
        }

    }
}

#[derive(Debug)]
struct Move(Direction, i32);


fn main() {
    let file_data: String = read_to_string("src/inputs/day1.txt").unwrap();
    let lines: Vec<&str> = file_data.split("\n").collect();

    let directions_and_steps: Vec<Move> = lines
        .iter()
        .map(
            |line| {
                let mut chars: Chars = line.chars();
                let direction: Direction = Direction::from(chars.next().unwrap());
                let step: i32 = chars.collect::<String>().parse().unwrap();
                Move(direction, step)
            }
        ).collect();

    #[derive(Debug, Copy, Clone)]
    struct CombinationAndZeroes(i32, i32);
    let dial_start: i32 = 50;

    let result: Vec<CombinationAndZeroes> = directions_and_steps
        .iter()
        .scan(
            CombinationAndZeroes(dial_start, 0),
            |combination_and_zeroes, next_move: &Move| {
                let (direction, mut step): (Direction, i32) = match next_move {
                    Move(Direction::L, x) => (Direction::L, -*x),
                    Move(Direction::R, x) => (Direction::R, *x),
                };
                println!("\n{:?}", step);
                let mut combination: i32 = combination_and_zeroes.0;
                let mut zeroes: i32 = combination_and_zeroes.1;
                if direction == Direction::L {
                    combination = 100 - combination;
                    step = -step;
                }

                // Add 1 to avoid counting the first zero
                combination += 1;
                combination = combination.rem_euclid(100);
                step -= 1;

                if combination == 0 {
                    zeroes += 1;
                }

                if 100 - combination <= step {
                    step -= 100-combination;
                    combination = 100;
                    zeroes += 1;
                    zeroes += step / 100;
                }
                combination += step;


                if direction == Direction::L {
                    combination = 100 - combination;
                }
                combination = combination.rem_euclid( 100);
                combination_and_zeroes.0 = combination;
                combination_and_zeroes.1 = zeroes;
                println!("{:?}", (combination_and_zeroes));
                Some(*combination_and_zeroes)
            }
        )
        .collect();
    println!("Answer: {:?}", result.last().unwrap().1);

}