use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::read_to_string;

enum LocationType {
	Path,
	Crystal,
}

impl LocationType {
	fn can_travel(&self) -> bool {
		matches!(self, LocationType::Path)
	}
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Coordinate {
	x: usize,
	y: usize,
}

#[derive(Default)]
struct Region {
	all_coordinates: HashMap<Coordinate, LocationType>,
	robot_locations: Vec<Coordinate>,
	shelter_locations: Vec<Coordinate>,
}

impl Region {
	fn is_empty(&self) -> bool {
		self.all_coordinates.is_empty()
	}
}

fn main() -> Result<(), Box<dyn Error>> {
	let regions: Vec<Region> = {
		let input = read_to_string("input.txt")?;

		let mut regions = Vec::new();
		let mut current_region = Region::default();
		let mut y = 0;
		for line in input.lines() {
			if line.is_empty() {
				y = 0;
				if !current_region.is_empty() {
					regions.push(current_region);
					current_region = Region::default();
				}
				continue;
			}
			for (x, c) in line.chars().enumerate() {
				match c {
					'#' => {
						current_region
							.all_coordinates
							.insert(Coordinate { x, y }, LocationType::Crystal);
					}
					'.' => {
						current_region
							.all_coordinates
							.insert(Coordinate { x, y }, LocationType::Path);
					}
					'@' => {
						current_region
							.all_coordinates
							.insert(Coordinate { x, y }, LocationType::Path);
						current_region.robot_locations.push(Coordinate { x, y });
					}
					'S' => {
						current_region
							.all_coordinates
							.insert(Coordinate { x, y }, LocationType::Path);
						current_region.shelter_locations.push(Coordinate { x, y });
					}
					_ => panic!("Unexpected character {c}"),
				}
			}
			y += 1;
		}

		if !current_region.is_empty() {
			regions.push(current_region);
		}
		regions
	};

	let mut instruction_count_product = 1;

	for region in regions {
		let mut robot_to_destination_distances: Vec<Vec<usize>> = Vec::new();
		for robot in region.robot_locations.iter() {
			let mut distance_to_shelter = vec![usize::MAX; region.shelter_locations.len()];
			let mut current_distance = 0;
			let mut current_locations = vec![robot.clone()];
			let mut visited_locations: HashSet<Coordinate> = HashSet::new();
			visited_locations.insert(robot.clone());
			while !current_locations.is_empty() && distance_to_shelter.contains(&usize::MAX) {
				current_distance += 1;
				let mut next_locations = Vec::new();
				for location in current_locations {
					let up = Coordinate {
						x: location.x,
						y: location.y - 1,
					};
					let right = Coordinate {
						x: location.x + 1,
						y: location.y,
					};
					let down = Coordinate {
						x: location.x,
						y: location.y + 1,
					};
					let left = Coordinate {
						x: location.x - 1,
						y: location.y,
					};

					if region
						.all_coordinates
						.get(&up)
						.map(|coord| coord.can_travel())
						.unwrap_or(false)
						&& !visited_locations.contains(&up)
					{
						if let Some(up_shelter_index) =
							region.shelter_locations.iter().position(|shelter| *shelter == up)
							&& current_distance < distance_to_shelter[up_shelter_index]
						{
							distance_to_shelter[up_shelter_index] = current_distance;
						}
						visited_locations.insert(up.clone());
						next_locations.push(up);
					}
					if region
						.all_coordinates
						.get(&right)
						.map(|coord| coord.can_travel())
						.unwrap_or(false)
						&& !visited_locations.contains(&right)
					{
						if let Some(right_shelter_index) =
							region.shelter_locations.iter().position(|shelter| *shelter == right)
							&& current_distance < distance_to_shelter[right_shelter_index]
						{
							distance_to_shelter[right_shelter_index] = current_distance;
						}
						visited_locations.insert(right.clone());
						next_locations.push(right);
					}
					if region
						.all_coordinates
						.get(&down)
						.map(|coord| coord.can_travel())
						.unwrap_or(false)
						&& !visited_locations.contains(&down)
					{
						if let Some(down_shelter_index) =
							region.shelter_locations.iter().position(|shelter| *shelter == down)
							&& current_distance < distance_to_shelter[down_shelter_index]
						{
							distance_to_shelter[down_shelter_index] = current_distance;
						}
						visited_locations.insert(down.clone());
						next_locations.push(down);
					}
					if region
						.all_coordinates
						.get(&left)
						.map(|coord| coord.can_travel())
						.unwrap_or(false)
						&& !visited_locations.contains(&left)
					{
						if let Some(left_shelter_index) =
							region.shelter_locations.iter().position(|shelter| *shelter == left)
							&& current_distance < distance_to_shelter[left_shelter_index]
						{
							distance_to_shelter[left_shelter_index] = current_distance;
						}
						visited_locations.insert(left.clone());
						next_locations.push(left);
					}
				}
				current_locations = next_locations;
			}
			robot_to_destination_distances.push(distance_to_shelter);
		}

		let shelter_indices: Vec<usize> = region
			.shelter_locations
			.iter()
			.enumerate()
			.map(|(index, _)| index)
			.collect();
		let region_distance = shelter_indices
			.iter()
			.permutations(region.shelter_locations.len())
			.map(|robot_shelter_map| {
				robot_shelter_map
					.iter()
					.enumerate()
					.fold(0usize, |distance, (robot_index, &&shelter_index)| {
						distance.saturating_add(robot_to_destination_distances[robot_index][shelter_index])
					})
			})
			.min()
			.unwrap();
		instruction_count_product *= region_distance;
	}

	println!("{instruction_count_product}");

	Ok(())
}
