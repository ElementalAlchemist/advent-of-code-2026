use std::collections::HashSet;
use std::error::Error;
use std::fs::read_to_string;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Coordinate {
	x: usize,
	y: usize,
}

fn main() -> Result<(), Box<dyn Error>> {
	let (tree_locations, max_x, max_y) = {
		let input = read_to_string("input.txt")?;
		let mut max_x = 0;
		let mut max_y = 0;
		let mut tree_locations: HashSet<Coordinate> = HashSet::new();
		for (y, row) in input.lines().enumerate() {
			max_y = max_y.max(y);
			for (x, c) in row.chars().enumerate() {
				max_x = max_x.max(x);
				if c == '#' {
					tree_locations.insert(Coordinate { x, y });
				}
			}
		}

		(tree_locations, max_x, max_y)
	};

	let mut squares: u32 = 0;
	for location in tree_locations.iter() {
		for offset_1 in 1..=(max_x - location.x) {
			for offset_2 in 0..=((max_y - location.y).min(location.x)) {
				let right = Coordinate {
					x: location.x + offset_1,
					y: location.y + offset_2,
				};
				let down = Coordinate {
					x: location.x - offset_2,
					y: location.y + offset_1,
				};
				let both = Coordinate {
					x: location.x + offset_1 - offset_2,
					y: location.y + offset_1 + offset_2,
				};

				if tree_locations.contains(&right) && tree_locations.contains(&down) && tree_locations.contains(&both) {
					squares += 1;
				}
			}
		}
	}

	println!("{squares}");

	Ok(())
}
