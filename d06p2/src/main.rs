use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::read_to_string;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Coordinate {
	x: i32,
	y: i32,
}

impl Coordinate {
	fn new(x: i32, y: i32) -> Self {
		Self { x, y }
	}
}

const X_1: i32 = 47;
const Y_1: i32 = 30;
const X_2: i32 = 29;
const Y_2: i32 = 59;
const X_3: i32 = 56;
const Y_3: i32 = 35;

fn main() -> Result<(), Box<dyn Error>> {
	let connections = {
		let input = read_to_string("input.txt")?;
		let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();

		for line in input.lines() {
			let (start_light, other_lights) = line.split_once('-').expect("Line has a proper connection syntax");
			let start_light: u32 = start_light.parse()?;
			for other_light in other_lights.split(',') {
				let other_light: u32 = other_light.parse()?;
				connections.entry(start_light).or_default().insert(other_light);
				connections.entry(other_light).or_default().insert(start_light);
			}
		}

		connections
	};

	let mut coordinates: HashMap<u32, Coordinate> = HashMap::new();
	coordinates.insert(2026, Coordinate::new(0, 0));

	let mut adjacent_to_2026: Vec<u32> = connections.get(&2026).unwrap().iter().copied().collect();
	let first_adjacent = adjacent_to_2026.pop().unwrap();
	coordinates.insert(first_adjacent, Coordinate::new(1, 0));
	let mut adjacent_to_2026_x = Vec::new();
	let mut adjacent_to_2026_y = Vec::new();
	let mut first_adjacent_check = connections.get(&first_adjacent).unwrap().clone();
	first_adjacent_check.remove(&2026);
	for node in adjacent_to_2026 {
		let mut node_adjacent_check = connections.get(&node).unwrap().clone();
		node_adjacent_check.remove(&2026);
		if first_adjacent_check.is_disjoint(&node_adjacent_check) {
			adjacent_to_2026_x.push(node);
		} else {
			adjacent_to_2026_y.push(node);
		}
	}
	assert!(adjacent_to_2026_x.len() == 1);
	assert!(adjacent_to_2026_y.len() == 2);
	coordinates.insert(adjacent_to_2026_x[0], Coordinate::new(-1, 0));
	coordinates.insert(adjacent_to_2026_y[0], Coordinate::new(0, 1));
	coordinates.insert(adjacent_to_2026_y[1], Coordinate::new(0, -1));

	let mut found_coordinates: HashSet<Coordinate> = coordinates.values().cloned().collect();

	let mut remaining_nodes: HashSet<u32> = connections.keys().copied().collect();
	remaining_nodes.retain(|node| !coordinates.contains_key(node));

	while remaining_nodes.contains(&1) || remaining_nodes.contains(&2) || remaining_nodes.contains(&3) {
		let mut remove_nodes: Vec<u32> = Vec::new();
		for remaining_node in remaining_nodes.iter() {
			let adjacent_nodes = connections.get(remaining_node).unwrap();
			let adjacent_coordinates: Vec<Coordinate> = adjacent_nodes
				.iter()
				.filter_map(|node| coordinates.get(node).cloned())
				.collect();
			if adjacent_coordinates.len() == 3 {
				let new_coordinate = {
					let mut x_coords = Vec::new();
					let mut y_coords = Vec::new();
					for coord in adjacent_coordinates.iter() {
						x_coords.push(coord.x);
						y_coords.push(coord.y);
					}
					x_coords.sort_unstable();
					y_coords.sort_unstable();
					Coordinate::new(x_coords[1], y_coords[1])
				};
				assert!(!found_coordinates.contains(&new_coordinate));
				coordinates.insert(*remaining_node, new_coordinate.clone());
				found_coordinates.insert(new_coordinate);
				remove_nodes.push(*remaining_node);
			} else if adjacent_coordinates.len() == 2 {
				let mut new_coordinate = Coordinate::new(adjacent_coordinates[0].x, adjacent_coordinates[1].y);
				if found_coordinates.contains(&new_coordinate) {
					new_coordinate = Coordinate::new(adjacent_coordinates[1].x, adjacent_coordinates[0].y);
				}
				assert!(!found_coordinates.contains(&new_coordinate));
				coordinates.insert(*remaining_node, new_coordinate.clone());
				found_coordinates.insert(new_coordinate);
				remove_nodes.push(*remaining_node);
			} else if adjacent_coordinates.len() == 1 {
				let mut new_coordinates = vec![
					Coordinate::new(adjacent_coordinates[0].x - 1, adjacent_coordinates[0].y),
					Coordinate::new(adjacent_coordinates[0].x + 1, adjacent_coordinates[0].y),
					Coordinate::new(adjacent_coordinates[0].x, adjacent_coordinates[0].y - 1),
					Coordinate::new(adjacent_coordinates[0].x, adjacent_coordinates[0].y + 1),
				];
				new_coordinates.retain(|coord| !found_coordinates.contains(coord));
				if new_coordinates.len() == 1 {
					let new_coordinate = new_coordinates.pop().unwrap();
					assert!(!found_coordinates.contains(&new_coordinate));
					coordinates.insert(*remaining_node, new_coordinate.clone());
					found_coordinates.insert(new_coordinate);
					remove_nodes.push(*remaining_node);
				}
			}
		}
		for node in remove_nodes {
			remaining_nodes.remove(&node);
		}
	}

	let coord_1 = coordinates.get(&1).unwrap().clone();
	let coord_2 = coordinates.get(&2).unwrap().clone();
	let coord_3 = coordinates.get(&3).unwrap().clone();

	let mut offset_x = X_1 - coord_1.x;
	let mut offset_y = Y_1 - coord_1.y;

	if coord_2.x + offset_x != X_2 {
		offset_x = -offset_x;
	}
	assert!(coord_2.x + offset_x == X_2);

	if coord_2.y + offset_y != Y_2 {
		offset_y = -offset_y;
	}
	assert!(coord_2.y + offset_y == Y_2);

	assert!(coord_3.x + offset_x == X_3);
	assert!(coord_3.y + offset_y == Y_3);

	println!("{offset_x},{offset_y}");

	Ok(())
}
