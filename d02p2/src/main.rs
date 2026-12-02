use std::error::Error;
use std::fs::read_to_string;

enum Waypoint {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet
}

impl Waypoint {
	fn from_color(c: char) -> Self {
		match c {
			'r' => Self::Red,
			'o' => Self::Orange,
			'y' => Self::Yellow,
			'g' => Self::Green,
			'b' => Self::Blue,
			'v' => Self::Violet,
			_ => panic!("Unknown color {c}")
		}
	}

	fn position(&self) -> u32 {
		match self {
		Self::Red => 0,
		Self::Orange => 1,
		Self::Yellow => 2,
		Self::Green => 3,
		Self::Blue => 4,
		Self::Violet => 5
		}
	}

	fn distance_between(&self, other: &Self) -> u32 {
		let other_location = 6 + other.position();
		let this_location = self.position();

		let distance = (other_location - this_location) % 6;
		if distance == 0 {
			// This means we're traveling to the same color waypoint, but we need to go to the next one.
			6
		} else {
			distance
		}
	}

	fn sort_position(&self) -> u32 {
		match self {
			Self::Red => 0,
			Self::Orange => 5,
			Self::Yellow => 4,
			Self::Green => 3,
			Self::Blue => 2,
			Self::Violet => 1
		}
	}
}

fn main() -> Result<(), Box<dyn Error>> {
	let instructions: Vec<Waypoint> = {
		let input = read_to_string("input.txt")?;
		let mut instructions = Vec::new();
		for c in input.chars() {
			if c == '\n' {
				continue;
			}
			instructions.push(Waypoint::from_color(c));
		}
		instructions.sort_by_key(|waypoint| waypoint.sort_position());
		instructions
	};

	let mut distance_traveled = 0;
	let mut current_waypoint = Waypoint::Red;

	for instruction in instructions {
		distance_traveled += current_waypoint.distance_between(&instruction);
		current_waypoint = instruction;
	}

	println!("{distance_traveled}");

	Ok(())
}
