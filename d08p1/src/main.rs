use std::error::Error;
use std::fs::read_to_string;

struct PasswordData {
	seed: String,
	start_pos: usize,
	length: usize,
}

fn main() -> Result<(), Box<dyn Error>> {
	let password_data: PasswordData = {
		let input = read_to_string("input.txt")?;

		let mut seed: Option<String> = None;
		let mut start_pos: Option<usize> = None;
		let mut length: Option<usize> = None;

		for line in input.lines() {
			if let Some(line) = line.strip_prefix("Seed: ") {
				seed = Some(line.to_string());
			} else if let Some(line) = line.strip_prefix("Password start: ") {
				start_pos = Some(line.parse()?);
			} else if let Some(line) = line.strip_prefix("Password length: ") {
				length = Some(line.parse()?);
			}
		}

		let seed = seed.expect("Missing seed in input");
		let start_pos = start_pos.expect("Missing start position in input");
		let length = length.expect("Missing length in input");

		PasswordData {
			seed,
			start_pos,
			length,
		}
	};

	let mut password = password_data.seed.clone();
	let necessary_length = password_data.start_pos + password_data.length;
	let mut step = 0;
	while password.len() < necessary_length {
		step += 1;
		let part_to_add: String = password.chars().skip(step - 1).take(step).collect();
		let part_to_add: String = part_to_add.chars().rev().collect();
		password.push_str(&part_to_add);
	}

	let password: String = password
		.chars()
		.skip(password_data.start_pos - 1)
		.take(password_data.length)
		.collect();
	println!("{password}");

	Ok(())
}
