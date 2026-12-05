use std::collections::HashSet;
use std::error::Error;
use std::fs::read_to_string;

#[derive(Debug)]
enum Button {
	Append(u32),
	Multiply(u32),
	Divide(u32),
	ReplaceDigit(String, String),
	Octal,
	Backspace,
}

impl Button {
	fn operate(&self, input: u32) -> u32 {
		match self {
			Self::Append(operand) => input * 10 + *operand,
			Self::Multiply(operand) => input * *operand,
			Self::Divide(operand) => input / *operand,
			Self::ReplaceDigit(pre, post) => {
				let input = input.to_string();
				let output = input.replace(pre, post);
				output.parse().unwrap()
			}
			Self::Octal => {
				let input = format!("{input:o}");
				input.parse().unwrap()
			}
			Self::Backspace => input / 10,
		}
	}
}

fn main() -> Result<(), Box<dyn Error>> {
	let buttons: Vec<Button> = {
		let input = read_to_string("input.txt")?;

		let mut buttons = Vec::new();
		for button_spec in input.split_whitespace() {
			let button_spec = button_spec
				.strip_circumfix('[', ']')
				.expect("Button specifications are wrapped in brackets");
			if let Some((pre, post)) = button_spec.split_once("->") {
				assert!(pre.len() == 1);
				assert!(post.len() == 1);
				buttons.push(Button::ReplaceDigit(pre.to_string(), post.to_string()));
			} else if let Some(operand) = button_spec.strip_prefix('*') {
				buttons.push(Button::Multiply(operand.parse()?));
			} else if let Some(operand) = button_spec.strip_prefix('/') {
				buttons.push(Button::Divide(operand.parse()?));
			} else if button_spec == "oct" {
				buttons.push(Button::Octal);
			} else if button_spec == "bksp" {
				buttons.push(Button::Backspace);
			} else {
				buttons.push(Button::Append(button_spec.parse()?));
			}
		}

		buttons
	};

	let mut numbers: HashSet<u32> = HashSet::new();
	numbers.insert(0);

	for _ in 0..3 {
		let mut next_numbers = Vec::new();
		for number in numbers.iter() {
			for button in buttons.iter() {
				next_numbers.push(button.operate(*number));
			}
		}
		for number in next_numbers {
			numbers.insert(number);
		}
	}

	let sum: u32 = numbers.into_iter().sum();
	println!("{sum}");

	Ok(())
}
