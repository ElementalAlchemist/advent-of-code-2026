use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::error::Error;
use std::fs::read_to_string;

#[derive(Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Coordinate {
	x: usize,
	y: usize,
}

struct RoomTemplate {
	recursive: Vec<Vec<char>>,
	mundane_walls: Vec<Coordinate>,
}

impl RoomTemplate {
	fn get_wall_set(&self, offset_x: usize, offset_y: usize) -> Vec<Coordinate> {
		self.mundane_walls
			.iter()
			.map(|coord| Coordinate {
				x: coord.x + offset_x,
				y: coord.y + offset_y,
			})
			.collect()
	}
}

#[derive(Eq, PartialEq)]
enum FileParseState {
	WaitingForRecursive,
	InRecursive,
	InMundane,
}

#[derive(Eq, PartialEq)]
struct RoomWalkProgress {
	distance_traveled: usize,
	coordinate: Coordinate,
	room_size: usize,
}

impl RoomWalkProgress {
	fn distance_from_right_edge(&self) -> usize {
		self.room_size - self.coordinate.x
	}
}

impl Ord for RoomWalkProgress {
	fn cmp(&self, other: &Self) -> Ordering {
		(self.distance_traveled + self.distance_from_right_edge())
			.cmp(&(other.distance_traveled + other.distance_from_right_edge()))
			.then_with(|| self.distance_traveled.cmp(&other.distance_traveled))
			.then_with(|| self.coordinate.cmp(&other.coordinate))
	}
}

impl PartialOrd for RoomWalkProgress {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

#[derive(Debug, Default)]
struct RoomCrossTimes {
	from_left: HashMap<usize, RoomDestinations>,
	from_top: HashMap<usize, RoomDestinations>,
	from_bottom: HashMap<usize, RoomDestinations>,
	from_right: HashMap<usize, RoomDestinations>,
}

impl RoomCrossTimes {
	fn is_empty(&self) -> bool {
		self.from_left.is_empty() && self.from_top.is_empty() && self.from_bottom.is_empty()
	}
}

#[derive(Debug, Default)]
struct RoomDestinations {
	to_right: HashMap<usize, usize>,
	to_top: HashMap<usize, usize>,
	to_bottom: HashMap<usize, usize>,
	to_left: HashMap<usize, usize>,
}

#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum ExitDirection {
	Right,
	Up,
	Down,
	Left,
}

#[derive(Eq, PartialEq)]
struct RecursiveWalkProgress {
	distance_traveled: usize,
	exiting_cell: Coordinate,
	exit_direction: ExitDirection,
	exit_offset: usize,
	room_size: usize,
	cell_size: usize,
}

impl RecursiveWalkProgress {
	fn distance_from_right_edge(&self) -> usize {
		(self.room_size - self.exiting_cell.x) * self.cell_size
	}
}

impl Ord for RecursiveWalkProgress {
	fn cmp(&self, other: &Self) -> Ordering {
		(self.distance_traveled + self.distance_from_right_edge())
			.cmp(&(other.distance_traveled + other.distance_from_right_edge()))
			.then_with(|| self.distance_traveled.cmp(&other.distance_traveled))
			.then_with(|| self.exiting_cell.cmp(&other.exiting_cell))
			.then_with(|| self.exit_direction.cmp(&other.exit_direction))
			.then_with(|| self.exit_offset.cmp(&other.exit_offset))
	}
}

impl PartialOrd for RecursiveWalkProgress {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

fn add_next_coordinates(
	progress_points: &mut BinaryHeap<Reverse<RoomWalkProgress>>,
	progress: &RoomWalkProgress,
	recursive_room_walls: &HashSet<Coordinate>,
	visited_points: &HashSet<Coordinate>,
	room_size: usize,
) {
	if progress.coordinate.x > 0 {
		let left_coordinate = Coordinate {
			x: progress.coordinate.x - 1,
			y: progress.coordinate.y,
		};
		if !visited_points.contains(&left_coordinate) && !recursive_room_walls.contains(&left_coordinate) {
			let left_progress = RoomWalkProgress {
				distance_traveled: progress.distance_traveled + 1,
				coordinate: left_coordinate,
				room_size,
			};
			progress_points.push(Reverse(left_progress));
		}
	}

	if progress.coordinate.y > 0 {
		let up_coordinate = Coordinate {
			x: progress.coordinate.x,
			y: progress.coordinate.y - 1,
		};
		if !visited_points.contains(&up_coordinate) && !recursive_room_walls.contains(&up_coordinate) {
			let up_progress = RoomWalkProgress {
				distance_traveled: progress.distance_traveled + 1,
				coordinate: up_coordinate,
				room_size,
			};
			progress_points.push(Reverse(up_progress));
		}
	}

	let right_coordinate = Coordinate {
		x: progress.coordinate.x + 1,
		y: progress.coordinate.y,
	};
	if right_coordinate.x < room_size
		&& !visited_points.contains(&right_coordinate)
		&& !recursive_room_walls.contains(&right_coordinate)
	{
		let right_progress = RoomWalkProgress {
			distance_traveled: progress.distance_traveled + 1,
			coordinate: right_coordinate,
			room_size,
		};
		progress_points.push(Reverse(right_progress));
	}

	let down_coordinate = Coordinate {
		x: progress.coordinate.x,
		y: progress.coordinate.y + 1,
	};
	if down_coordinate.y < room_size
		&& !visited_points.contains(&down_coordinate)
		&& !recursive_room_walls.contains(&down_coordinate)
	{
		let down_progress = RoomWalkProgress {
			distance_traveled: progress.distance_traveled + 1,
			coordinate: down_coordinate,
			room_size,
		};
		progress_points.push(Reverse(down_progress));
	}
}

fn add_recursion(
	mut search_progress: BinaryHeap<Reverse<RecursiveWalkProgress>>,
	recursive_room_cross_times: &HashMap<char, RoomCrossTimes>,
	direction_cross_times: &mut HashMap<usize, RoomDestinations>,
	room_template: &RoomTemplate,
	path_start: usize,
	room_size: usize,
	cell_size: usize,
) {
	while let Some(Reverse(progress)) = search_progress.pop() {
		if progress.exiting_cell.x == room_size - 1 && progress.exit_direction == ExitDirection::Right {
			direction_cross_times
				.entry(path_start)
				.or_default()
				.to_right
				.entry(progress.exiting_cell.y * cell_size + progress.exit_offset)
				.or_insert(progress.distance_traveled);
			continue;
		}
		if progress.exiting_cell.y == 0 && progress.exit_direction == ExitDirection::Up {
			direction_cross_times
				.entry(path_start)
				.or_default()
				.to_top
				.entry(progress.exiting_cell.x * cell_size + progress.exit_offset)
				.or_insert(progress.distance_traveled);
			continue;
		}
		if progress.exiting_cell.y == room_size - 1 && progress.exit_direction == ExitDirection::Down {
			direction_cross_times
				.entry(path_start)
				.or_default()
				.to_bottom
				.entry(progress.exiting_cell.x * cell_size + progress.exit_offset)
				.or_insert(progress.distance_traveled);
			continue;
		}
		if progress.exiting_cell.x == 0 && progress.exit_direction == ExitDirection::Left {
			direction_cross_times
				.entry(path_start)
				.or_default()
				.to_left
				.entry(progress.exiting_cell.y * cell_size + progress.exit_offset)
				.or_insert(progress.distance_traveled);
			continue;
		}

		let next_cell = match progress.exit_direction {
			ExitDirection::Up => {
				if progress.exiting_cell.y == 0 {
					continue;
				}
				Coordinate {
					x: progress.exiting_cell.x,
					y: progress.exiting_cell.y - 1,
				}
			}
			ExitDirection::Right => Coordinate {
				x: progress.exiting_cell.x + 1,
				y: progress.exiting_cell.y,
			},
			ExitDirection::Down => Coordinate {
				x: progress.exiting_cell.x,
				y: progress.exiting_cell.y + 1,
			},
			ExitDirection::Left => {
				if progress.exiting_cell.x == 0 {
					continue;
				}
				Coordinate {
					x: progress.exiting_cell.x - 1,
					y: progress.exiting_cell.y,
				}
			}
		};

		let Some(next_cell_room) = room_template
			.recursive
			.get(next_cell.y)
			.and_then(|row| row.get(next_cell.x))
			.copied()
		else {
			continue;
		};

		let Some(next_cell_data) = recursive_room_cross_times.get(&next_cell_room) else {
			continue;
		};

		let routes = match progress.exit_direction {
			ExitDirection::Up => &next_cell_data.from_bottom,
			ExitDirection::Right => &next_cell_data.from_left,
			ExitDirection::Down => &next_cell_data.from_top,
			ExitDirection::Left => &next_cell_data.from_right,
		};

		if let Some(destinations) = routes.get(&progress.exit_offset) {
			for (&exit_offset, &distance) in destinations.to_top.iter() {
				let progress = RecursiveWalkProgress {
					distance_traveled: progress.distance_traveled + distance + 1,
					exiting_cell: next_cell.clone(),
					exit_direction: ExitDirection::Up,
					exit_offset,
					room_size,
					cell_size,
				};
				search_progress.push(Reverse(progress));
			}
			for (&exit_offset, &distance) in destinations.to_right.iter() {
				let progress = RecursiveWalkProgress {
					distance_traveled: progress.distance_traveled + distance + 1,
					exiting_cell: next_cell.clone(),
					exit_direction: ExitDirection::Right,
					exit_offset,
					room_size,
					cell_size,
				};
				search_progress.push(Reverse(progress));
			}
			for (&exit_offset, &distance) in destinations.to_bottom.iter() {
				let progress = RecursiveWalkProgress {
					distance_traveled: progress.distance_traveled + distance + 1,
					exiting_cell: next_cell.clone(),
					exit_direction: ExitDirection::Down,
					exit_offset,
					room_size,
					cell_size,
				};
				search_progress.push(Reverse(progress));
			}
			for (&exit_offset, &distance) in destinations.to_left.iter() {
				let progress = RecursiveWalkProgress {
					distance_traveled: progress.distance_traveled + distance + 1,
					exiting_cell: next_cell.clone(),
					exit_direction: ExitDirection::Left,
					exit_offset,
					room_size,
					cell_size,
				};
				search_progress.push(Reverse(progress));
			}
		}
	}
}

fn main() -> Result<(), Box<dyn Error>> {
	let (room_size, room_templates) = {
		let input = read_to_string("input.txt")?;

		let mut room_size: usize = 0;
		let mut room_templates: HashMap<char, RoomTemplate> = HashMap::new();

		let mut current_room = ' ';
		let mut parse_state = FileParseState::WaitingForRecursive;
		let mut recursive: Vec<Vec<char>> = Vec::new();
		let mut mundane_walls: Vec<Coordinate> = Vec::new();
		let mut mundane_y = 0;
		for line in input.lines() {
			if line.is_empty() {
				if parse_state == FileParseState::InMundane {
					let new_template = RoomTemplate {
						recursive,
						mundane_walls,
					};
					room_templates.insert(current_room, new_template);
					recursive = Vec::new();
					mundane_walls = Vec::new();
					parse_state = FileParseState::WaitingForRecursive;
				} else if parse_state == FileParseState::InRecursive {
					parse_state = FileParseState::InMundane;
					mundane_y = 0;
				}
				continue;
			}

			if let Some(room) = line.strip_prefix("Room \"")
				&& let Some(room) = room.strip_suffix("\":")
			{
				assert!(room.len() == 1);
				current_room = room.chars().next().unwrap();
				parse_state = FileParseState::WaitingForRecursive;
				continue;
			}

			if room_size == 0 {
				room_size = line.len();
			}
			match parse_state {
				FileParseState::WaitingForRecursive | FileParseState::InRecursive => {
					parse_state = FileParseState::InRecursive;
					recursive.push(line.chars().collect());
				}
				FileParseState::InMundane => {
					for (x, c) in line.chars().enumerate() {
						if c == '#' {
							mundane_walls.push(Coordinate { x, y: mundane_y });
						}
					}
					mundane_y += 1;
				}
			}
		}

		if !recursive.is_empty() || !mundane_walls.is_empty() {
			room_templates.insert(
				current_room,
				RoomTemplate {
					recursive,
					mundane_walls,
				},
			);
		}

		(room_size, room_templates)
	};

	// Room -> (input y coord -> (output y coord, distance))
	let mut recursive_room_cross_times: HashMap<char, RoomCrossTimes> = HashMap::new();
	for (room_id, room_template) in room_templates.iter() {
		let mut recursive_room_walls: Vec<Vec<Coordinate>> = Vec::new();
		for (y, row) in room_template.recursive.iter().enumerate() {
			for (x, other_room) in row.iter().enumerate() {
				let other_room_template = room_templates.get(other_room).expect("Rooms don't all map");
				let other_room_walls = other_room_template.get_wall_set(x * room_size, y * room_size);
				recursive_room_walls.push(other_room_walls);
			}
		}

		let recursive_room_walls: HashSet<Coordinate> = recursive_room_walls.into_iter().flatten().collect();
		let room_size = room_size * room_size;

		let mut cross_times: RoomCrossTimes = RoomCrossTimes::default();
		for start_y in 0..room_size {
			let start_coord = Coordinate { x: 0, y: start_y };
			if recursive_room_walls.contains(&start_coord) {
				continue;
			}

			let start_progress = RoomWalkProgress {
				distance_traveled: 0,
				coordinate: start_coord,
				room_size,
			};
			let mut progress_points: BinaryHeap<Reverse<RoomWalkProgress>> = BinaryHeap::new();
			progress_points.push(Reverse(start_progress));
			let mut visited_points: HashSet<Coordinate> = HashSet::new();

			while let Some(Reverse(progress)) = progress_points.pop() {
				if progress.coordinate.x == room_size - 1 {
					cross_times
						.from_left
						.entry(start_y)
						.or_default()
						.to_right
						.entry(progress.coordinate.y)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.y == 0 {
					cross_times
						.from_left
						.entry(start_y)
						.or_default()
						.to_top
						.entry(progress.coordinate.x)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.y == room_size - 1 {
					cross_times
						.from_left
						.entry(start_y)
						.or_default()
						.to_bottom
						.entry(progress.coordinate.x)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.x == 0 && progress.coordinate.y != start_y {
					cross_times
						.from_left
						.entry(start_y)
						.or_default()
						.to_left
						.entry(progress.coordinate.y)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if visited_points.contains(&progress.coordinate) {
					continue;
				}
				visited_points.insert(progress.coordinate.clone());

				add_next_coordinates(
					&mut progress_points,
					&progress,
					&recursive_room_walls,
					&visited_points,
					room_size,
				);
			}
		}

		for start_x in 0..room_size {
			let start_coord = Coordinate { x: start_x, y: 0 };
			if recursive_room_walls.contains(&start_coord) {
				continue;
			}

			let start_progress = RoomWalkProgress {
				distance_traveled: 0,
				coordinate: start_coord,
				room_size,
			};
			let mut progress_points: BinaryHeap<Reverse<RoomWalkProgress>> = BinaryHeap::new();
			progress_points.push(Reverse(start_progress));
			let mut visited_points: HashSet<Coordinate> = HashSet::new();

			while let Some(Reverse(progress)) = progress_points.pop() {
				if progress.coordinate.x == room_size - 1 {
					cross_times
						.from_top
						.entry(start_x)
						.or_default()
						.to_right
						.entry(progress.coordinate.y)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.y == room_size - 1 {
					cross_times
						.from_top
						.entry(start_x)
						.or_default()
						.to_bottom
						.entry(progress.coordinate.x)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.y == 0 && progress.coordinate.x != start_x {
					cross_times
						.from_top
						.entry(start_x)
						.or_default()
						.to_top
						.entry(progress.coordinate.x)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.x == 0 {
					cross_times
						.from_top
						.entry(start_x)
						.or_default()
						.to_left
						.entry(progress.coordinate.y)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if visited_points.contains(&progress.coordinate) {
					continue;
				}
				visited_points.insert(progress.coordinate.clone());

				add_next_coordinates(
					&mut progress_points,
					&progress,
					&recursive_room_walls,
					&visited_points,
					room_size,
				);
			}
		}

		for start_x in 0..room_size {
			let start_coord = Coordinate {
				x: start_x,
				y: room_size - 1,
			};
			if recursive_room_walls.contains(&start_coord) {
				continue;
			}

			let start_progress = RoomWalkProgress {
				distance_traveled: 0,
				coordinate: start_coord,
				room_size,
			};
			let mut progress_points: BinaryHeap<Reverse<RoomWalkProgress>> = BinaryHeap::new();
			progress_points.push(Reverse(start_progress));
			let mut visited_points: HashSet<Coordinate> = HashSet::new();

			while let Some(Reverse(progress)) = progress_points.pop() {
				if progress.coordinate.x == room_size - 1 {
					cross_times
						.from_bottom
						.entry(start_x)
						.or_default()
						.to_right
						.entry(progress.coordinate.y)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.y == 0 {
					cross_times
						.from_bottom
						.entry(start_x)
						.or_default()
						.to_top
						.entry(progress.coordinate.x)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.y == room_size - 1 && progress.coordinate.x != start_x {
					cross_times
						.from_bottom
						.entry(start_x)
						.or_default()
						.to_bottom
						.entry(progress.coordinate.x)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.x == 0 {
					cross_times
						.from_bottom
						.entry(start_x)
						.or_default()
						.to_left
						.entry(progress.coordinate.y)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if visited_points.contains(&progress.coordinate) {
					continue;
				}
				visited_points.insert(progress.coordinate.clone());

				add_next_coordinates(
					&mut progress_points,
					&progress,
					&recursive_room_walls,
					&visited_points,
					room_size,
				);
			}
		}

		for start_y in 0..room_size {
			let start_coord = Coordinate {
				x: room_size - 1,
				y: start_y,
			};
			if recursive_room_walls.contains(&start_coord) {
				continue;
			}

			let start_progress = RoomWalkProgress {
				distance_traveled: 0,
				coordinate: start_coord,
				room_size,
			};
			let mut progress_points: BinaryHeap<Reverse<RoomWalkProgress>> = BinaryHeap::new();
			progress_points.push(Reverse(start_progress));
			let mut visited_points: HashSet<Coordinate> = HashSet::new();

			while let Some(Reverse(progress)) = progress_points.pop() {
				if progress.coordinate.x == room_size - 1 && progress.coordinate.y != start_y {
					cross_times
						.from_right
						.entry(start_y)
						.or_default()
						.to_right
						.entry(progress.coordinate.y)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.y == 0 {
					cross_times
						.from_right
						.entry(start_y)
						.or_default()
						.to_top
						.entry(progress.coordinate.x)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.y == room_size - 1 {
					cross_times
						.from_right
						.entry(start_y)
						.or_default()
						.to_bottom
						.entry(progress.coordinate.x)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if progress.coordinate.x == 0 {
					cross_times
						.from_right
						.entry(start_y)
						.or_default()
						.to_left
						.entry(progress.coordinate.y)
						.or_insert(progress.distance_traveled);
					continue;
				}

				if visited_points.contains(&progress.coordinate) {
					continue;
				}
				visited_points.insert(progress.coordinate.clone());

				add_next_coordinates(
					&mut progress_points,
					&progress,
					&recursive_room_walls,
					&visited_points,
					room_size,
				);
			}
		}

		if !cross_times.is_empty() {
			recursive_room_cross_times.insert(*room_id, cross_times);
		}
	}

	for recurse_count in 1..=8 {
		let mut grid_size = room_size * room_size;
		for _ in 0..recurse_count {
			grid_size *= room_size;
		}
		let cell_size = grid_size / room_size;

		let mut new_cross_times: HashMap<char, RoomCrossTimes> = HashMap::new();

		for (room_id, room_template) in room_templates.iter() {
			for (row_index, row) in room_template.recursive.iter().enumerate() {
				let start_room = row[0];
				let Some(start_room_data) = recursive_room_cross_times.get(&start_room) else {
					continue;
				};

				for (path_start_y, cell_path_ends) in start_room_data.from_left.iter() {
					let mut search_progress: BinaryHeap<Reverse<RecursiveWalkProgress>> = BinaryHeap::new();
					for (out_coord, distance) in cell_path_ends.to_top.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate { x: 0, y: row_index },
							exit_direction: ExitDirection::Up,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_bottom.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate { x: 0, y: row_index },
							exit_direction: ExitDirection::Down,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_right.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate { x: 0, y: row_index },
							exit_direction: ExitDirection::Right,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_left.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate { x: 0, y: row_index },
							exit_direction: ExitDirection::Left,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}

					let direction_cross_times = &mut new_cross_times.entry(*room_id).or_default().from_left;

					add_recursion(
						search_progress,
						&recursive_room_cross_times,
						direction_cross_times,
						room_template,
						row_index * cell_size + *path_start_y,
						room_size,
						cell_size,
					);
				}
			}

			for (column_index, cell) in room_template.recursive[0].iter().enumerate() {
				let Some(start_room_data) = recursive_room_cross_times.get(cell) else {
					continue;
				};

				for (path_start_x, cell_path_ends) in start_room_data.from_top.iter() {
					let mut search_progress: BinaryHeap<Reverse<RecursiveWalkProgress>> = BinaryHeap::new();
					for (out_coord, distance) in cell_path_ends.to_right.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate { x: column_index, y: 0 },
							exit_direction: ExitDirection::Right,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_bottom.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate { x: column_index, y: 0 },
							exit_direction: ExitDirection::Down,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_top.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate { x: column_index, y: 0 },
							exit_direction: ExitDirection::Up,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_left.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate { x: column_index, y: 0 },
							exit_direction: ExitDirection::Left,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}

					let direction_cross_times = &mut new_cross_times.entry(*room_id).or_default().from_top;

					add_recursion(
						search_progress,
						&recursive_room_cross_times,
						direction_cross_times,
						room_template,
						column_index * cell_size + *path_start_x,
						room_size,
						cell_size,
					);
				}
			}

			for (column_index, cell) in room_template.recursive[room_size - 1].iter().enumerate() {
				let Some(start_room_data) = recursive_room_cross_times.get(cell) else {
					continue;
				};

				for (path_start_x, cell_path_ends) in start_room_data.from_bottom.iter() {
					let mut search_progress: BinaryHeap<Reverse<RecursiveWalkProgress>> = BinaryHeap::new();
					for (out_coord, distance) in cell_path_ends.to_right.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate {
								x: column_index,
								y: room_size - 1,
							},
							exit_direction: ExitDirection::Right,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_top.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate {
								x: column_index,
								y: room_size - 1,
							},
							exit_direction: ExitDirection::Up,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_bottom.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate {
								x: column_index,
								y: room_size - 1,
							},
							exit_direction: ExitDirection::Down,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_left.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate {
								x: column_index,
								y: room_size - 1,
							},
							exit_direction: ExitDirection::Left,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}

					let direction_cross_times = &mut new_cross_times.entry(*room_id).or_default().from_bottom;

					add_recursion(
						search_progress,
						&recursive_room_cross_times,
						direction_cross_times,
						room_template,
						column_index * cell_size + *path_start_x,
						room_size,
						cell_size,
					);
				}
			}

			for (row_index, row) in room_template.recursive.iter().enumerate() {
				let start_room = row[room_size - 1];
				let Some(start_room_data) = recursive_room_cross_times.get(&start_room) else {
					continue;
				};

				for (path_start_y, cell_path_ends) in start_room_data.from_right.iter() {
					let mut search_progress: BinaryHeap<Reverse<RecursiveWalkProgress>> = BinaryHeap::new();
					for (out_coord, distance) in cell_path_ends.to_right.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate {
								x: room_size - 1,
								y: row_index,
							},
							exit_direction: ExitDirection::Right,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_top.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate {
								x: room_size - 1,
								y: row_index,
							},
							exit_direction: ExitDirection::Up,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_bottom.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate {
								x: room_size - 1,
								y: row_index,
							},
							exit_direction: ExitDirection::Down,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}
					for (out_coord, distance) in cell_path_ends.to_left.iter() {
						let start_progress = RecursiveWalkProgress {
							distance_traveled: *distance,
							exiting_cell: Coordinate {
								x: room_size - 1,
								y: row_index,
							},
							exit_direction: ExitDirection::Left,
							exit_offset: *out_coord,
							room_size,
							cell_size,
						};
						search_progress.push(Reverse(start_progress));
					}

					let direction_cross_times = &mut new_cross_times.entry(*room_id).or_default().from_right;

					add_recursion(
						search_progress,
						&recursive_room_cross_times,
						direction_cross_times,
						room_template,
						row_index * cell_size + *path_start_y,
						room_size,
						cell_size,
					);
				}
			}
		}
		recursive_room_cross_times = new_cross_times;
	}

	let answer = recursive_room_cross_times
		.get(&'T')
		.unwrap()
		.from_left
		.values()
		.map(|destinations| destinations.to_right.values().copied().min())
		.min()
		.flatten()
		.unwrap();
	println!("{answer}");

	Ok(())
}
