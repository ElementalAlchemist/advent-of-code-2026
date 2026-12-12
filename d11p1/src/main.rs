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
	fn calculate(&self, accumulator: i64) -> i64 {
		match self {
			Self::AddTo(operand) => accumulator + operand,
			Self::SubFrom(operand) => operand - accumulator,
		}
	}
}

enum Condition {
	LessThan(i64),
	GreaterThan(i64),
}

impl Condition {
	fn check(&self, accumulator: i64) -> bool {
		match self {
			Self::LessThan(num) => accumulator < *num,
			Self::GreaterThan(num) => accumulator > *num,
		}
	}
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

	let mut accumulator = 2026;
	for instruction in instructions {
		if instruction
			.condition
			.map(|cond| cond.check(accumulator))
			.unwrap_or(true)
		{
			accumulator = instruction.instruction.calculate(accumulator);
		}
	}

	println!("{accumulator}");

	Ok(())
}
