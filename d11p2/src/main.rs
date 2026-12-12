use std::error::Error;
use std::fs::read_to_string;

struct Instruction {
	instruction: CoreInstruction,
	condition: Option<Condition>,
}

enum CoreInstruction {
	AddTo(i64),
	SubFrom(i64),
}

impl CoreInstruction {
	fn reverse_calculate(&self, accumulator: i64) -> i64 {
		match self {
			Self::AddTo(operand) => accumulator - operand,
			Self::SubFrom(operand) => operand - accumulator,
		}
	}
}

enum Condition {
	LessThan(i64),
	GreaterThan(i64),
}

fn main() -> Result<(), Box<dyn Error>> {
	let instructions: Vec<Instruction> = {
		let input = read_to_string("input.txt")?;
		let mut instructions = Vec::new();

		for mut line in input.lines() {
			line = line.trim_prefix("acc = ");
			let condition = if let Some((operation, condition)) = line.split_once(" if acc ") {
				line = operation;
				let (condition_type, compare_against) = condition.split_once(' ').expect("Invalid input");
				match condition_type {
					"<" => Some(Condition::LessThan(compare_against.parse()?)),
					">" => Some(Condition::GreaterThan(compare_against.parse()?)),
					_ => unimplemented!(),
				}
			} else {
				None
			};
			let instruction = if let Some(operand) = line.strip_prefix("acc + ") {
				CoreInstruction::AddTo(operand.parse()?)
			} else if let Some(operand) = line.strip_suffix(" - acc") {
				CoreInstruction::SubFrom(operand.parse()?)
			} else {
				panic!("Invalid input");
			};

			instructions.push(Instruction { instruction, condition });
		}

		instructions
	};

	let mut input_ranges = vec![(2026, 2026)];
	for instruction in instructions.iter().rev() {
		let mut new_ranges = Vec::new();
		match instruction.condition.as_ref() {
			Some(Condition::LessThan(comparison)) => {
				for (min, max) in input_ranges {
					if (min..=max).contains(comparison) {
						new_ranges.push((*comparison, max));
					} else if min >= *comparison {
						new_ranges.push((min, max));
					}

					let mut new_min = instruction.instruction.reverse_calculate(min);
					let mut new_max = instruction.instruction.reverse_calculate(max);
					if new_min > new_max {
						std::mem::swap(&mut new_min, &mut new_max);
					}

					if (new_min..=new_max).contains(comparison) {
						let truncated_max = comparison - 1;
						if truncated_max >= new_min {
							new_ranges.push((new_min, truncated_max));
						}
					} else if new_max < *comparison {
						new_ranges.push((new_min, new_max));
					}
				}

				new_ranges.sort_unstable();
				let mut combined_ranges = Vec::new();
				for (range_min, range_max) in new_ranges {
					match combined_ranges.last_mut() {
						Some((_, previous_max)) => {
							if *previous_max + 1 >= range_min {
								*previous_max = range_max;
							} else {
								combined_ranges.push((range_min, range_max));
							}
						}
						None => combined_ranges.push((range_min, range_max)),
					}
				}
				new_ranges = combined_ranges;
			}
			Some(Condition::GreaterThan(comparison)) => {
				for (min, max) in input_ranges {
					if (min..=max).contains(comparison) {
						new_ranges.push((min, *comparison));
					} else if max <= *comparison {
						new_ranges.push((min, max));
					}

					let mut new_min = instruction.instruction.reverse_calculate(min);
					let mut new_max = instruction.instruction.reverse_calculate(max);
					if new_min > new_max {
						std::mem::swap(&mut new_min, &mut new_max);
					}

					if (new_min..=new_max).contains(comparison) {
						let truncated_min = comparison + 1;
						if truncated_min <= new_max {
							new_ranges.push((truncated_min, new_max));
						}
					} else if new_min > *comparison {
						new_ranges.push((new_min, new_max));
					}
				}

				new_ranges.sort_unstable();
				let mut combined_ranges = Vec::new();
				for (range_min, range_max) in new_ranges {
					match combined_ranges.last_mut() {
						Some((_, previous_max)) => {
							if *previous_max + 1 >= range_min {
								*previous_max = range_max;
							} else {
								combined_ranges.push((range_min, range_max));
							}
						}
						None => combined_ranges.push((range_min, range_max)),
					}
				}
				new_ranges = combined_ranges;
			}
			None => {
				for (min, max) in input_ranges {
					let mut new_min = instruction.instruction.reverse_calculate(min);
					let mut new_max = instruction.instruction.reverse_calculate(max);
					if new_min > new_max {
						std::mem::swap(&mut new_min, &mut new_max);
					}
					new_ranges.push((new_min, new_max));
				}
			}
		}
		input_ranges = new_ranges;
	}

	let mut accumulator_count = 0;
	for (min, max) in input_ranges {
		accumulator_count += max - min + 1;
	}

	println!("{accumulator_count}");

	Ok(())
}
