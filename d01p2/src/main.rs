use std::collections::HashMap;
use std::error::Error;
use std::fs::read_to_string;

fn main() -> Result<(), Box<dyn Error>> {
	let mut numbers: Vec<i32> = {
		let input = read_to_string("input.txt")?;
		let mut numbers = Vec::new();
		for line in input.lines() {
			numbers.push(line.parse()?);
		}
		numbers
	};

	let mut counts: HashMap<i32, usize> = HashMap::new();
	for number in numbers.iter() {
		*counts.entry(*number).or_default() += 1;
	}

	numbers.sort_by_key(|num| *counts.get(num).unwrap());
	numbers.dedup();
	numbers.reverse();

	let num_1 = numbers.pop().unwrap();
	let num_2 = numbers.pop().unwrap();
	let num_3 = numbers.pop().unwrap();

	let result = num_1 * num_2 * num_3;
	println!("{num_1} * {num_2} * {num_3} = {result}");

	Ok(())
}
