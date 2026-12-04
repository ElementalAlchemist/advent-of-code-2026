use std::error::Error;
use std::fs::read_to_string;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Color {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet,
}

fn main() -> Result<(), Box<dyn Error>> {
	let barcode: Vec<Option<Color>> = {
		let input = read_to_string("input.txt")?;
		let mut barcode = Vec::new();
		for c in input.chars() {
			let instruction = match c {
				'r' => Some(Color::Red),
				'o' => Some(Color::Orange),
				'y' => Some(Color::Yellow),
				'g' => Some(Color::Green),
				'b' => Some(Color::Blue),
				'v' => Some(Color::Violet),
				'?' => None,
				_ => continue,
			};
			barcode.push(instruction);
		}
		barcode
	};

	let mut min_window_size = 0;
	'window: for window_size in 1..=barcode.len() {
		let mut window: Vec<Option<Color>> = barcode.iter().copied().take(window_size).collect();
		for (instruction_index, instruction) in barcode.iter().enumerate().skip(window_size) {
			if instruction.is_none() {
				continue;
			}
			let window_instruction = &mut window[instruction_index % window_size];
			if window_instruction == instruction {
				continue;
			}
			if window_instruction.is_none() {
				*window_instruction = *instruction;
				continue;
			}
			continue 'window;
		}
		min_window_size = window_size;
		break;
	}

	if min_window_size == 0 {
		panic!("Found barcode with 0-size window");
	}

	println!("{min_window_size}");

	Ok(())
}
