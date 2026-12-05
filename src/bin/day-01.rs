use std::collections::HashMap;
use std::fs;
use std::io::Read;

fn day1() {
    let input = fs::read_to_string("./src/inputs/01-2.txt").expect("Error reading a file");
    let data: Vec<usize> = input
        .lines()
        .map(|line| line.trim().parse().expect("error convert to vec"))
        .collect();
    println!("{:?}", data);

    let mut map: HashMap<usize, usize> = HashMap::new();

    for &i in &data {
        let count = map.entry(i).or_insert(0);
        *count += 1;
    }
    println!("{:?}", map);

    let mut values: Vec<_> = map.iter().collect();
    values.sort_by(|a, b| a.1.cmp(b.1));
    let top_three: Vec<usize> = values.iter().take(3).map(|j| *j.0).collect();
    println!("{:?}", top_three);

    let mut answer: usize = 1;
    for &k in &top_three {
        answer *= k;
    }

    println!("Answer: {}", answer)
}

fn main() {
    day1()
}
