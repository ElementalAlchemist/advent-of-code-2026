use std::collections::HashMap;
use std::error::Error;
use std::fs::read_to_string;

#[derive(Clone)]
struct Coordinate {
	x: i32,
	y: i32,
}

impl Coordinate {
	fn new(x: i32, y: i32) -> Self {
		Self { x, y }
	}

	fn between(lhs: &Self, rhs: &Self) -> Self {
		Self::new((lhs.x + rhs.x) / 2, (lhs.y + rhs.y) / 2)
	}

	fn with_offset(&self, offset: &Self) -> Self {
		Self {
			x: self.x + offset.x,
			y: self.y + offset.y,
		}
	}
}

struct FromInstruction {
	from: String,
	offset: Coordinate,
}

enum Instruction {
	At(Coordinate),
	From(FromInstruction),
	Between(String, String),
}

fn get_coordinate(
	instructions: &HashMap<String, Instruction>,
	location: &str,
	known_coord_cache: &mut HashMap<String, Coordinate>,
) -> Coordinate {
	if let Some(coord) = known_coord_cache.get(location) {
		return coord.clone();
	}
	let instruction = instructions.get(location).unwrap();
	let coord = match instruction {
		Instruction::At(coord) => coord.clone(),
		Instruction::From(from_data) => {
			let from_coord = get_coordinate(instructions, &from_data.from, known_coord_cache);
			from_coord.with_offset(&from_data.offset)
		}
		Instruction::Between(location_1, location_2) => {
			let coord_1 = get_coordinate(instructions, location_1, known_coord_cache);
			let coord_2 = get_coordinate(instructions, location_2, known_coord_cache);
			Coordinate::between(&coord_1, &coord_2)
		}
	};
	known_coord_cache.insert(location.to_string(), coord.clone());
	coord
}

fn main() -> Result<(), Box<dyn Error>> {
	let instructions: HashMap<String, Instruction> = {
		let input = read_to_string("input.txt")?;

		let mut instructions = HashMap::new();
		for instruction in input.lines() {
			let (location, instruction) = instruction
				.split_once(" is ")
				.expect("Input lines are well-formed definitions");
			let location = location.to_string();

			let instruction = if let Some(coord) = instruction.strip_prefix("at ") {
				let (coord_x, coord_y) = coord.split_once(',').expect("coordinate");
				Instruction::At(Coordinate::new(coord_x.parse()?, coord_y.parse()?))
			} else if let Some((coord, other_location)) = instruction.split_once(" from ") {
				let (coord_x, coord_y) = coord.split_once(',').expect("coordinate");
				let offset = Coordinate::new(coord_x.parse()?, coord_y.parse()?);
				let from = other_location.to_string();
				Instruction::From(FromInstruction { from, offset })
			} else if let Some((first_other, second_other)) = instruction.split_once(" and ") {
				let first_other = first_other
					.strip_prefix("between ")
					.expect("Between instruction starts with \"between\"");
				let first_other = first_other.to_string();
				let second_other = second_other.to_string();
				Instruction::Between(first_other, second_other)
			} else {
				panic!("Invalid instruction line found");
			};

			instructions.insert(location, instruction);
		}

		instructions
	};

	let mut known_coord_cache: HashMap<String, Coordinate> = HashMap::new();

	let coordinate = get_coordinate(&instructions, "SHOVEL", &mut known_coord_cache);

	println!("{},{}", coordinate.x, coordinate.y);

	Ok(())
}
