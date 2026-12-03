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
		for offset in 1..=((max_x - location.x).min(max_y - location.y)) {
			let right = Coordinate {
				x: location.x + offset,
				y: location.y,
			};
			let down = Coordinate {
				x: location.x,
				y: location.y + offset,
			};
			let both = Coordinate {
				x: location.x + offset,
				y: location.y + offset,
			};
			if tree_locations.contains(&right) && tree_locations.contains(&down) && tree_locations.contains(&both) {
				squares += 1;
			}
		}
	}

	println!("{squares}");

	Ok(())
}
