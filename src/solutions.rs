use std::{
    fs,
    io::{self, Read},
};

fn read_lines(filename: &str) -> Result<Vec<String>, io::Error> {
    let mut file = fs::File::open(filename)?;
    let size = file.metadata()?.len();

    let mut buf = String::with_capacity(size as usize);
    file.read_to_string(&mut buf)?;

    Ok(buf
        .split("\n")
        .filter_map(|x| {
            let x = x.trim();
            if x.is_empty() {
                None
            } else {
                Some(x.to_string())
            }
        })
        .collect())
}

pub mod puzzle1 {
    use std::collections::HashMap;

    use super::read_lines;

    const INPUT_FILE: &str = "./inputs/puzzle1.txt";

    pub fn get_input() -> Vec<u32> {
        read_lines(INPUT_FILE)
            .expect(&format!("Failed to read input file: {INPUT_FILE}"))
            .into_iter()
            .map(|x| x.parse().expect(&format!("Unexpected input: {x}")))
            .collect()
    }

    pub fn solve_part_1(input: &[u32]) {
        let mut record = HashMap::new();
        for num in input {
            record.entry(num).and_modify(|v| *v += 1u8).or_insert(0);
        }

        let mut sorted: Vec<(&u32, u8)> = record.into_iter().collect();
        sorted.sort_by(|a, b| b.1.cmp(&a.1));

        let mut solution = 1;
        for idx in 0..3 {
            solution *= sorted[idx].0;
        }

        println!("Part 1 Solution: {solution}")
    }

    pub fn solve_part_2(input: &[u32]) {
        let mut record = HashMap::new();
        for num in input {
            record.entry(num).and_modify(|v| *v += 1u8).or_insert(0);
        }

        let mut sorted: Vec<(&u32, u8)> = record.into_iter().collect();
        sorted.sort_by(|a, b| a.1.cmp(&b.1));

        let mut solution = 1;
        for idx in 0..3 {
            solution *= sorted[idx].0;
        }

        println!("Part 2 Solution: {solution}")
    }
}
