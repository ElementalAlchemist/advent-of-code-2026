use std::error::Error;
use std::fs::read_to_string;

struct PasswordData {
	seed: String,
	start_pos: usize,
	length: usize,
}

/// Gets the step number that would copy into a position. Subtract the seed length first.
/// For example, for a seed of length 5, position 20 (position 15 after subtracting the seed) would
/// be populated on the 5th copy step.
fn copy_step_from_position(input: usize) -> usize {
	// In order to work backward, we need to figure out which step of the copy a character is from.
	// Characters are copied according to the triangle number series (step N copies N(N+1)/2 characters),
	// so we can use the quadratic equation to work backward.
	// When reversing triangle numbers using the quadratic formula, A and B are each 1/2, and C is the input.
	// Because A and B are 1/2, this implementation is a simplified version.
	// A perfect triangle number is at the end of its copy step, which includes all the numbers before it,
	// so we need to ceil() the result.
	let input = input as f64; // input shouldn't *quite* be big enough to lose data here
	// We want a positive number of steps, so we only take the positive result
	let result = -0.5 + (0.25 + 2.0 * input).sqrt();
	result.ceil() as usize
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

	let seed_len = password_data.seed.len();
	let mut start_pos = password_data.start_pos + 100000000000000 - seed_len;
	let mut last_pos = start_pos + password_data.length - 1;

	for _ in 0..2 {
		let start_from_step = copy_step_from_position(start_pos);
		let last_from_step = copy_step_from_position(last_pos);

		let start_step_end_pos = start_from_step * (start_from_step + 1) / 2;
		let last_step_end_pos = last_from_step * (last_from_step + 1) / 2;

		// All the other numbers are (currently) 1-indexed, so this one should, too
		let start_step_pos = start_step_end_pos - start_pos + 1;
		let last_step_pos = last_step_end_pos - last_pos + 1;

		let new_start_pos = start_from_step + start_step_pos;
		let new_last_pos = last_from_step + last_step_pos;

		start_pos = new_start_pos;
		last_pos = new_last_pos;
	}

	let required_password_length = start_pos.max(last_pos) + seed_len;
	let start_index = start_pos.min(last_pos) + seed_len - 1; // Return to 0-index

	let mut password = password_data.seed.clone();
	let mut step = 0;
	while password.len() < required_password_length {
		step += 1;
		let part_to_add: String = password.chars().skip(step - 1).take(step).collect();
		let part_to_add: String = part_to_add.chars().rev().collect();
		password.push_str(&part_to_add);
	}

	let password: String = password.chars().skip(start_index).take(password_data.length).collect();
	println!("{password}");

	Ok(())
}
