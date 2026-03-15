use std::fs::read_to_string;

fn joltage_rec(bank: &str, n_choices: usize) -> u64 {
    if n_choices <= 0 {
        return 0
    }

    assert![!(bank.is_empty() && n_choices > 0)];

    let (digit_idx, this_digit) = bank[0..(bank.len()-n_choices + 1)]
        .chars()
        .map(|ch| ch.to_digit(10).unwrap())
        .enumerate()
        .fold((0, 0), |(idx_max, v_max), (idx, v)|
            if v <= v_max {
                (idx_max, v_max)
            } else {
                (idx, v)
            }
        );

    let inner_joltage = joltage_rec(&bank[digit_idx + 1..bank.len()], n_choices - 1);

    ((this_digit as u64) * 10u64.pow((n_choices - 1) as u32)) as u64 + inner_joltage
}


fn main() {
    let file_input: String = read_to_string("bin/inputs/day3.txt")
        .unwrap();

    let battery_banks: Vec<&str> = file_input
        .split("\n")
        .collect();

    let max_joltages: Vec<u64> = battery_banks.iter()
        .map(|bank| joltage_rec(bank, 12))
        .collect();

    println!("Day 3: {}", max_joltages.iter().sum::<u64>());
}
