use std::fs;

use anyhow::Result;

type IntType = u64;

enum Num {
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
}

impl Num {
    fn new(n: IntType) -> Self {
        match n {
            0 => Self::Zero,
            1 => Self::One,
            2 => Self::Two,
            3 => Self::Three,
            4 => Self::Four,
            5 => Self::Five,
            6 => Self::Six,
            7 => Self::Seven,
            8 => Self::Eight,
            9 => Self::Nine,
            _ => panic!("I can't take it Daddy! It's toooo BIG!"),
        }
    }
    fn to_int(&self) -> IntType {
        match self {
            Self::Zero => 0,
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
            Self::Five => 5,
            Self::Six => 6,
            Self::Seven => 7,
            Self::Eight => 8,
            Self::Nine => 9,
        }
    }
    fn to_num(first: Self, second: Self) -> IntType {
        first.to_int() * 10 + second.to_int()
    }
    fn get_first(vec: &Vec<IntType>) -> (Self, IntType) {
        let mut biggest: IntType = 0;
        let mut position: IntType = 0;
        let mut vec = vec.clone();
        let _ = vec.pop();
        for (n, m) in vec.iter().enumerate() {
            let v = *m;
            if v > biggest {
                biggest = v;
                position = n as IntType;
            }
        }
        (Self::new(biggest), position)
    }
    fn get_last(vec: &Vec<IntType>, cutoff_index: IntType) -> Self {
        let mut biggest: IntType = 0;
        let mut vec = vec.clone();
        vec.reverse();
        for _ in 0..cutoff_index + 1 {
            let _ = vec.pop();
        }
        for n in vec {
            if n > biggest {
                biggest = n;
            }
        }
        Self::new(biggest)
    }
}

fn main() -> Result<()> {
    let string = fs::read_to_string("input.txt")?;
    let mut collector: Vec<IntType> = Vec::new();
    for line in string.lines() {
        let vec: Vec<IntType> = line
            .chars()
            .map(|c| c.to_digit(10).unwrap() as IntType)
            .collect();
        let (first, cutoff_index) = Num::get_first(&vec);
        let second = Num::get_last(&vec, cutoff_index);
        collector.push(Num::to_num(first, second));
    }
    let collector_sum: IntType = collector.iter().sum();
    dbg!(&collector_sum);
    Ok(())
}
