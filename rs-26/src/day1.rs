use std::collections::HashMap;
use std::fs;

pub fn main() {
    let input = fs::read_to_string("01.txt").unwrap();

    let mut occurences = HashMap::new();
    for line in input.lines() {
        let id = line.parse::<u32>().unwrap();
        *occurences.entry(id).or_insert(0) += 1u32;
    }

    let mut sorted = occurences.into_iter().collect::<Vec<_>>();
    sorted.sort_by_key(|x| x.1);

    println!(
        "{} {}",
        prod(&sorted[sorted.len() - 3..]),
        prod(&sorted[..3])
    );
}

fn prod(range: &[(u32, u32)]) -> u32 {
    range.iter().map(|x| x.0).product::<u32>()
}
