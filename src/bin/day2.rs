use std::fs::read_to_string;
use num_traits::pow;

fn n_digits(n: &i64) -> usize {
    if *n < 10 {
        return 1;
    }
    let mut m: f64 = *n as f64;
    let mut n_digits: usize = 1;
    while m > 10.0 {
        m /= 10.0;
        n_digits += 1;
    }
    n_digits
}

fn prime_factors(n: &i64) -> Vec<(i64, i64)> {
    let sqrt_n: i64 = ((*n) as f64).sqrt().floor() as i64;
    let mut factors: Vec<(i64, i64)> = Vec::new();
    factors.push((*n, 1));
    for factor in 2..=sqrt_n {
        if n % factor == 0 {
            factors.push((factor, n/factor));
        }
    }
    factors
}


fn multiple_of_two_factors(n: &i64) -> Vec<(i64, i64)> {
    let sqrt_n: i64 = ((*n) as f64).sqrt().ceil() as i64;
    let mut factors: Vec<(i64, i64)> = Vec::new();
    let mut power_of_2: usize = 1;

    while pow(2, power_of_2) <= sqrt_n {
        if n % pow(2, power_of_2) == 0 {
            factors.push((pow(2, power_of_2), n / pow(2, power_of_2)))
        }
        power_of_2 += 1;
    }
    factors
}

fn integer_divide(
    a: i64,
    b: i64,
    round_up: bool,
) -> i64 {
    let res: f64 = (a as f64) / b as f64;
    if round_up {
        res.ceil() as i64
    } else {
        res.floor() as i64
    }
}


fn get_range_of_n_digits_in_range(
    lower: i64,
    upper: i64,
    n_digits: i64,
) -> (i64, i64) {
    let lower: i64 = std::cmp::max(lower, pow(10, (n_digits - 1) as usize));
    let upper: i64 = std::cmp::min(upper, pow(10, n_digits as usize) - 1);
    (lower, upper)
}


fn get_fake_ids_in_range(
    lower: &i64,
    upper: &i64,
    part_2: bool,
) -> std::collections::HashSet<i64> {
    let n_digits_lower = n_digits(lower);
    let n_digits_upper = n_digits(upper);

    let mut unique_fake_ids: std::collections::HashSet<i64> = std::collections::HashSet::new();

    for n_digit in std::cmp::max(2, n_digits_lower)..=n_digits_upper {
        let power = n_digit - 1;

        let prime_factors = if part_2 {
            prime_factors(&(n_digit as i64))
        } else {
            multiple_of_two_factors(&(n_digit as i64))
        };

        let inner_lower = if n_digit == n_digits_lower {*lower} else {pow(10, power)};
        let inner_upper = if n_digit == n_digits_upper {*upper} else {pow(10, power + 1) - 1};

        for (factor_a, factor_b) in prime_factors {
            for (inner_factor_of_2_a, inner_factor_b) in [
                (factor_a, factor_b),
                (factor_b, factor_a)
            ] {
                let multiple: i64 = (0..=inner_factor_of_2_a - 1).map(
                    |i| {
                        pow(10, (i * inner_factor_b) as usize)
                    }).reduce(
                    |a, b| {a + b}
                ).unwrap();

                let inner_lower_multiples: i64 = integer_divide(inner_lower, multiple, true);
                let inner_upper_multiples: i64 = integer_divide(inner_upper, multiple, false);

                let range_of_repeated_digit_multiples: (i64, i64) = get_range_of_n_digits_in_range(
                    inner_lower_multiples,
                    inner_upper_multiples,
                    inner_factor_b,
                );

                for possible_multiple in range_of_repeated_digit_multiples.0..range_of_repeated_digit_multiples.1 + 1 {
                    unique_fake_ids.insert(possible_multiple * multiple);
                }

                // don't double count factors
                if inner_factor_of_2_a == inner_factor_b ||
                    inner_factor_of_2_a == 1 ||
                    inner_factor_b == 1 ||
                    !part_2 {break}
            }
        }
    }

    unique_fake_ids
}


fn main() {
    for part in ["part_1", "part_2"] {
        let file_input = read_to_string("bin/inputs/day2.txt").expect("");
        let unique_fake_ids: Vec<std::collections::HashSet<i64>> =
            file_input
                .split(",")
                .map(
                    |range: &str| {
                        let numbers: Vec<&str> = range.split('-').collect();
                        (
                            numbers.get(0).unwrap().parse::<i64>().unwrap(),
                            numbers.get(1).unwrap().parse::<i64>().unwrap(),
                        )
                    }
                ).map(
                |n|
                    get_fake_ids_in_range(&n.0, &n.1, part == "part_2")
            ).collect::<Vec<std::collections::HashSet<i64>>>();
        let sum_of_fake_ids: i64 = unique_fake_ids
            .iter()
            .map(
                |h| h.iter().sum::<i64>()
            ).sum::<i64>();
        println!("{}: {:.?}", part, sum_of_fake_ids);
    }
}
