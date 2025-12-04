use std::fs;

use anyhow::Result;

type IntType = u64;
const NUM_OF_BATTERIES: IntType = 12;

fn get_biggest_possible(
    vec: &Vec<IntType>,
    batteries: IntType,
    position: IntType,
    cutoff_index: IntType,
) -> (IntType, IntType) {
    let mut vec = vec.clone();
    let mut biggest: IntType = 0;
    let mut new_position: IntType = 0;

    for _ in 0..batteries - 1 - position {
        let _ = vec.pop();
    }
    vec.reverse();
    for _ in 0..cutoff_index {
        let _ = vec.pop();
    }
    vec.reverse();

    for (n, m) in vec.iter().enumerate() {
        let v = *m;
        if v > biggest {
            biggest = v;
            new_position = n as IntType;
        }
    }
    let new_cutoff_index = cutoff_index + 1 + new_position;

    // 01234567890123456 index
    // 00b00000000000000 2 + 1
    // xxx000400b0000000 3 + 1 + 2 + 1

    (biggest, new_cutoff_index)
}

fn main() -> Result<()> {
    let string = fs::read_to_string("input.txt")?;
    let num_of_batteries = NUM_OF_BATTERIES;
    let mut collector: Vec<IntType> = Vec::new();
    for line in string.lines() {
        let vec: Vec<IntType> = line
            .chars()
            .map(|c| c.to_digit(10).unwrap() as IntType)
            .collect();
        let mut cutoff_index: IntType = 0;
        let mut small_collector: Vec<IntType> = Vec::new();
        for position in 0..num_of_batteries {
            let (ab, new_cutoff_index) =
                get_biggest_possible(&vec, num_of_batteries, position, cutoff_index);
            small_collector
                .push(ab * (10 as IntType).pow((num_of_batteries - 1 - position) as u32));
            cutoff_index = new_cutoff_index;
        }
        let small_collector_sum = small_collector.iter().sum();
        collector.push(small_collector_sum);
    }
    let collector_sum: IntType = collector.iter().sum();
    println!("The total joltage is {}", &collector_sum);

    Ok(())
}
