use itertools::Itertools;
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap, HashSet};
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

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Coordinate {
	x: usize,
	y: usize,
}

impl Coordinate {
	fn distance_to(&self, other: &Self) -> usize {
		self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
	}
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

#[derive(Eq, PartialEq)]
struct InstructionProgress<'a> {
	instruction_count: usize,
	locations: Vec<Coordinate>,
	destinations: &'a Vec<Coordinate>,
}

impl<'a> InstructionProgress<'a> {
	fn min_remaining_instructions(&self) -> usize {
		self.locations
			.iter()
			.zip(self.destinations.iter())
			.map(|(location, destination)| location.distance_to(destination))
			.max()
			.unwrap()
	}
}

impl<'a> Ord for InstructionProgress<'a> {
	fn cmp(&self, other: &Self) -> Ordering {
		(self.instruction_count + self.min_remaining_instructions())
			.cmp(&(other.instruction_count + other.min_remaining_instructions()))
			.then_with(|| self.instruction_count.cmp(&other.instruction_count))
			.then_with(|| self.locations.cmp(&other.locations))
			.then_with(|| self.destinations.cmp(other.destinations))
	}
}

impl<'a> PartialOrd for InstructionProgress<'a> {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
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
		let mut shortest_distance = usize::MAX;
		let mut robot_closest_shelters: Vec<usize> = Vec::new();
		for robot_shelter_map in shelter_indices.iter().permutations(region.shelter_locations.len()) {
			let distance =
				robot_shelter_map
					.iter()
					.enumerate()
					.fold(0usize, |distance, (robot_index, &&shelter_index)| {
						distance.saturating_add(robot_to_destination_distances[robot_index][shelter_index])
					});
			if distance < shortest_distance {
				shortest_distance = distance;
				robot_closest_shelters = robot_shelter_map.iter().copied().copied().collect();
			}
		}
		assert!(!robot_closest_shelters.is_empty());

		let destination: Vec<Coordinate> = robot_closest_shelters
			.iter()
			.map(|closest_shelter| region.shelter_locations[*closest_shelter].clone())
			.collect();
		let mut instruction_progress_points: BinaryHeap<Reverse<InstructionProgress>> = BinaryHeap::new();
		instruction_progress_points.push(Reverse(InstructionProgress {
			instruction_count: 0,
			locations: region.robot_locations.clone(),
			destinations: &destination,
		}));
		let mut tried_locations: HashSet<Vec<Coordinate>> = HashSet::new();

		let mut instruction_count = 0;
		while let Some(Reverse(instruction_progress)) = instruction_progress_points.pop() {
			if instruction_progress.locations == destination {
				instruction_count = instruction_progress.instruction_count;
				break;
			}

			if tried_locations.contains(&instruction_progress.locations) {
				continue;
			}
			tried_locations.insert(instruction_progress.locations.clone());

			let up_locations: Vec<Coordinate> = instruction_progress
				.locations
				.iter()
				.map(|loc| {
					let up_loc = Coordinate { x: loc.x, y: loc.y - 1 };
					if let Some(LocationType::Path) = region.all_coordinates.get(&up_loc) {
						up_loc
					} else {
						loc.clone()
					}
				})
				.collect();
			if !tried_locations.contains(&up_locations) {
				let up_progress = InstructionProgress {
					instruction_count: instruction_progress.instruction_count + 1,
					locations: up_locations,
					destinations: &destination,
				};
				instruction_progress_points.push(Reverse(up_progress));
			}

			let right_locations: Vec<Coordinate> = instruction_progress
				.locations
				.iter()
				.map(|loc| {
					let right_loc = Coordinate { x: loc.x + 1, y: loc.y };
					if let Some(LocationType::Path) = region.all_coordinates.get(&right_loc) {
						right_loc
					} else {
						loc.clone()
					}
				})
				.collect();
			if !tried_locations.contains(&right_locations) {
				let right_progress = InstructionProgress {
					instruction_count: instruction_progress.instruction_count + 1,
					locations: right_locations,
					destinations: &destination,
				};
				instruction_progress_points.push(Reverse(right_progress));
			}

			let down_locations: Vec<Coordinate> = instruction_progress
				.locations
				.iter()
				.map(|loc| {
					let down_loc = Coordinate { x: loc.x, y: loc.y + 1 };
					if let Some(LocationType::Path) = region.all_coordinates.get(&down_loc) {
						down_loc
					} else {
						loc.clone()
					}
				})
				.collect();
			if !tried_locations.contains(&down_locations) {
				let down_progress = InstructionProgress {
					instruction_count: instruction_progress.instruction_count + 1,
					locations: down_locations,
					destinations: &destination,
				};
				instruction_progress_points.push(Reverse(down_progress));
			}

			let left_locations: Vec<Coordinate> = instruction_progress
				.locations
				.iter()
				.map(|loc| {
					let left_loc = Coordinate { x: loc.x - 1, y: loc.y };
					if let Some(LocationType::Path) = region.all_coordinates.get(&left_loc) {
						left_loc
					} else {
						loc.clone()
					}
				})
				.collect();
			if !tried_locations.contains(&left_locations) {
				let left_progress = InstructionProgress {
					instruction_count: instruction_progress.instruction_count + 1,
					locations: left_locations,
					destinations: &destination,
				};
				instruction_progress_points.push(Reverse(left_progress));
			}
		}

		instruction_count_product *= instruction_count;
	}

	println!("{instruction_count_product}");

	Ok(())
}
