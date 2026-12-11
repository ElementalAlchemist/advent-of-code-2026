use std::collections::HashSet;
use std::error::Error;
use std::fs::read_to_string;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Direction {
	Up,
	Right,
	Down,
	Left,
}

impl Direction {
	fn all_directions() -> Vec<Self> {
		vec![Self::Up, Self::Right, Self::Down, Self::Left]
	}
}

#[derive(Clone, Copy)]
enum BoardPosition {
	Obstruction,
	ConnectDirection(Direction, Direction),
	UnknownDirection,
}

fn connectable_direction_pair(board: &[Vec<BoardPosition>], x: usize, y: usize) -> Option<(Direction, Direction)> {
	let mut unobstructed_directions: Vec<Direction> = Vec::new();
	let mut connected_directions: Vec<Direction> = Vec::new();

	if y > 0 {
		match board[y - 1][x] {
			BoardPosition::Obstruction => (),
			BoardPosition::ConnectDirection(d1, d2) if d1 == Direction::Down || d2 == Direction::Down => {
				connected_directions.push(Direction::Up);
				unobstructed_directions.push(Direction::Up);
			}
			BoardPosition::ConnectDirection(_, _) => (),
			BoardPosition::UnknownDirection => unobstructed_directions.push(Direction::Up),
		}
	}

	let right_cell = board[y].get(x + 1).copied().unwrap_or(BoardPosition::Obstruction);
	match right_cell {
		BoardPosition::Obstruction => (),
		BoardPosition::ConnectDirection(d1, d2) if d1 == Direction::Left || d2 == Direction::Left => {
			connected_directions.push(Direction::Right);
			unobstructed_directions.push(Direction::Right);
		}
		BoardPosition::ConnectDirection(_, _) => (),
		BoardPosition::UnknownDirection => unobstructed_directions.push(Direction::Right),
	}

	let down_cell = board.get(y + 1).map(|row| row[x]).unwrap_or(BoardPosition::Obstruction);
	match down_cell {
		BoardPosition::Obstruction => (),
		BoardPosition::ConnectDirection(d1, d2) if d1 == Direction::Up || d2 == Direction::Up => {
			connected_directions.push(Direction::Down);
			unobstructed_directions.push(Direction::Down);
		}
		BoardPosition::ConnectDirection(_, _) => (),
		BoardPosition::UnknownDirection => unobstructed_directions.push(Direction::Down),
	}

	if x > 0 {
		match board[y][x - 1] {
			BoardPosition::Obstruction => (),
			BoardPosition::ConnectDirection(d1, d2) if d1 == Direction::Right || d2 == Direction::Right => {
				connected_directions.push(Direction::Left);
				unobstructed_directions.push(Direction::Left);
			}
			BoardPosition::ConnectDirection(_, _) => (),
			BoardPosition::UnknownDirection => unobstructed_directions.push(Direction::Left),
		}
	}

	if connected_directions.len() == 2 {
		Some((connected_directions[0], connected_directions[1]))
	} else if unobstructed_directions.len() == 2 {
		Some((unobstructed_directions[0], unobstructed_directions[1]))
	} else {
		None
	}
}

fn solve_board_where_possible(mainboard: &mut [Vec<BoardPosition>]) {
	loop {
		let mut changed_board = false;

		for y in 0..mainboard.len() {
			for x in 0..mainboard[y].len() {
				let BoardPosition::UnknownDirection = mainboard[y][x] else {
					continue;
				};
				if let Some((direction_1, direction_2)) = connectable_direction_pair(mainboard, x, y) {
					mainboard[y][x] = BoardPosition::ConnectDirection(direction_1, direction_2);
					changed_board = true;
				}
			}
		}

		if !changed_board {
			break;
		}
	}
}

fn add_guess(mut mainboard: Vec<Vec<BoardPosition>>) -> Option<Vec<Vec<BoardPosition>>> {
	let unknown_count: usize = mainboard
		.iter()
		.map(|row| {
			row.iter()
				.filter(|cell| matches!(cell, BoardPosition::UnknownDirection))
				.count()
		})
		.sum();
	println!("Adding guess: {unknown_count}");

	solve_board_where_possible(&mut mainboard);

	let mut next_open_position: Option<(usize, usize)> = None;
	'position: for (y, row) in mainboard.iter().enumerate() {
		for (x, cell) in row.iter().enumerate() {
			if let BoardPosition::UnknownDirection = cell {
				next_open_position = Some((x, y));
				break 'position;
			}
		}
	}

	let Some((x, y)) = next_open_position else {
		// In the examples and input, the top left corner isn't an obstruction. If it was, I could offset this.
		let mut visited_nodes: HashSet<(usize, usize)> = HashSet::new();
		let mut current_nodes = vec![(0, 0)];
		while let Some((x, y)) = current_nodes.pop() {
			let Some(BoardPosition::ConnectDirection(d1, d2)) = mainboard.get(y).and_then(|row| row.get(x)) else {
				// We've connected to a non-connected-trace node, which is invalid.
				return None;
			};
			if visited_nodes.contains(&(x, y)) {
				continue;
			}
			visited_nodes.insert((x, y));
			for d in [d1, d2] {
				match d {
					Direction::Up => {
						if y == 0 {
							return None;
						}
						let (BoardPosition::ConnectDirection(Direction::Down, _)
						| BoardPosition::ConnectDirection(_, Direction::Down)) = mainboard[y - 1][x]
						else {
							return None;
						};
						current_nodes.push((x, y - 1));
					}
					Direction::Right => {
						let Some(
							BoardPosition::ConnectDirection(Direction::Left, _)
							| BoardPosition::ConnectDirection(_, Direction::Left),
						) = mainboard[y].get(x + 1)
						else {
							return None;
						};
						current_nodes.push((x + 1, y));
					}
					Direction::Down => {
						let Some(
							BoardPosition::ConnectDirection(Direction::Up, _)
							| BoardPosition::ConnectDirection(_, Direction::Up),
						) = mainboard.get(y + 1).map(|row| row[x])
						else {
							return None;
						};
						current_nodes.push((x, y + 1));
					}
					Direction::Left => {
						if x == 0 {
							return None;
						}
						let (BoardPosition::ConnectDirection(Direction::Right, _)
						| BoardPosition::ConnectDirection(_, Direction::Right)) = mainboard[y][x - 1]
						else {
							return None;
						};
						current_nodes.push((x - 1, y));
					}
				}
			}
		}

		for (y, row) in mainboard.iter().enumerate() {
			for (x, cell) in row.iter().enumerate() {
				if let BoardPosition::ConnectDirection(_, _) = cell
					&& !visited_nodes.contains(&(x, y))
				{
					return None;
				}
			}
		}

		return Some(mainboard);
	};

	// Try to detect cycles (which would've formed while solving) to cut off known bad paths
	let mut all_visited_nodes: HashSet<(usize, usize)> = HashSet::new();
	let next_in_direction = |direction, x, y| match direction {
		Direction::Up => (x, y - 1),
		Direction::Right => (x + 1, y),
		Direction::Down => (x, y + 1),
		Direction::Left => (x - 1, y),
	};
	for (y, row) in mainboard.iter().enumerate() {
		for (x, cell) in row.iter().enumerate() {
			if all_visited_nodes.contains(&(x, y)) {
				continue;
			}
			let BoardPosition::ConnectDirection(d1, _) = *cell else {
				continue;
			};

			let mut previous = (x, y);
			let mut current = next_in_direction(d1, x, y);
			let mut current_loop_visited: HashSet<(usize, usize)> = HashSet::new();
			current_loop_visited.insert((x, y));

			while let BoardPosition::ConnectDirection(d1, d2) = mainboard[current.1][current.0] {
				let mut next = next_in_direction(d1, current.0, current.1);
				if next == previous {
					next = next_in_direction(d2, current.0, current.1);
				}
				if current_loop_visited.contains(&next) {
					return None;
				}
				current_loop_visited.insert(current);
				previous = current;
				current = next;
			}
			all_visited_nodes = all_visited_nodes.union(&current_loop_visited).copied().collect();
		}
	}

	let all_direction_pairs = [
		(Direction::Up, Direction::Down),
		(Direction::Left, Direction::Right),
		(Direction::Right, Direction::Down),
		(Direction::Down, Direction::Left),
		(Direction::Up, Direction::Right),
		(Direction::Up, Direction::Left),
	];

	'direction: for (d1, d2) in all_direction_pairs {
		// Here, we need to check that the guess is valid (that won't be checked later)
		for d in [d1, d2] {
			match d {
				Direction::Up => {
					if y == 0 {
						continue 'direction;
					}
					let (BoardPosition::ConnectDirection(Direction::Down, _)
					| BoardPosition::ConnectDirection(_, Direction::Down)
					| BoardPosition::UnknownDirection) = mainboard[y - 1][x]
					else {
						continue 'direction;
					};
				}
				Direction::Right => {
					let next_cell = mainboard[y].get(x + 1).copied().unwrap_or(BoardPosition::Obstruction);
					let (BoardPosition::ConnectDirection(Direction::Left, _)
					| BoardPosition::ConnectDirection(_, Direction::Left)
					| BoardPosition::UnknownDirection) = next_cell
					else {
						continue 'direction;
					};
				}
				Direction::Down => {
					let next_cell = mainboard
						.get(y + 1)
						.map(|row| row[x])
						.unwrap_or(BoardPosition::Obstruction);
					let (BoardPosition::ConnectDirection(Direction::Up, _)
					| BoardPosition::ConnectDirection(_, Direction::Up)
					| BoardPosition::UnknownDirection) = next_cell
					else {
						continue 'direction;
					};
				}
				Direction::Left => {
					if x == 0 {
						continue 'direction;
					}
					let (BoardPosition::ConnectDirection(Direction::Right, _)
					| BoardPosition::ConnectDirection(_, Direction::Right)
					| BoardPosition::UnknownDirection) = mainboard[y][x - 1]
					else {
						continue 'direction;
					};
				}
			}
		}

		// Also check the other directions don't try to connect in
		for d in Direction::all_directions().into_iter().filter(|d| *d != d1 && *d != d2) {
			match d {
				Direction::Up => {
					if y == 0 {
						continue;
					}
					if let BoardPosition::ConnectDirection(Direction::Down, _)
					| BoardPosition::ConnectDirection(_, Direction::Down) = mainboard[y - 1][x]
					{
						continue 'direction;
					}
				}
				Direction::Right => {
					if let Some(
						BoardPosition::ConnectDirection(Direction::Left, _)
						| BoardPosition::ConnectDirection(_, Direction::Left),
					) = mainboard[y].get(x + 1)
					{
						continue 'direction;
					}
				}
				Direction::Down => {
					if let Some(
						BoardPosition::ConnectDirection(Direction::Up, _)
						| BoardPosition::ConnectDirection(_, Direction::Up),
					) = mainboard.get(y + 1).map(|row| row[x])
					{
						continue 'direction;
					}
				}
				Direction::Left => {
					if x == 0 {
						continue;
					}
					if let BoardPosition::ConnectDirection(Direction::Right, _)
					| BoardPosition::ConnectDirection(_, Direction::Right) = mainboard[y][x - 1]
					{
						continue 'direction;
					}
				}
			}
		}

		let mut new_mainboard = mainboard.clone();
		new_mainboard[y][x] = BoardPosition::ConnectDirection(d1, d2);
		if let Some(final_mainboard) = add_guess(new_mainboard) {
			return Some(final_mainboard);
		}
	}

	None
}

fn main() -> Result<(), Box<dyn Error>> {
	let mainboard: Vec<Vec<BoardPosition>> = {
		let input = read_to_string("input.txt")?;

		let mut board = Vec::new();
		for line in input.lines() {
			let mut row = Vec::new();
			for c in line.chars() {
				row.push(match c {
					'|' => BoardPosition::ConnectDirection(Direction::Up, Direction::Down),
					'-' => BoardPosition::ConnectDirection(Direction::Left, Direction::Right),
					'F' => BoardPosition::ConnectDirection(Direction::Right, Direction::Down),
					'7' => BoardPosition::ConnectDirection(Direction::Down, Direction::Left),
					'L' => BoardPosition::ConnectDirection(Direction::Up, Direction::Right),
					'J' => BoardPosition::ConnectDirection(Direction::Up, Direction::Left),
					'.' => BoardPosition::UnknownDirection,
					'#' => BoardPosition::Obstruction,
					_ => panic!("Unexpected character {c}"),
				});
			}
			board.push(row);
		}

		board
	};

	let full_board = add_guess(mainboard).expect("No solution found");

	let mut print_time = 0;
	for (y, row) in full_board.iter().enumerate() {
		for (x, cell) in row.iter().enumerate() {
			match cell {
				BoardPosition::Obstruction => (),
				BoardPosition::ConnectDirection(direction1, direction2) => {
					let position_factor = 1 + y + x * 1000;
					let trace_print_time = match (direction1, direction2) {
						(Direction::Up, Direction::Down) | (Direction::Down, Direction::Up) => 2 * position_factor,
						(Direction::Right, Direction::Left) | (Direction::Left, Direction::Right) => {
							3 * position_factor
						}
						(Direction::Right, Direction::Down) | (Direction::Down, Direction::Right) => {
							5 * position_factor
						}
						(Direction::Down, Direction::Left) | (Direction::Left, Direction::Down) => 7 * position_factor,
						(Direction::Up, Direction::Right) | (Direction::Right, Direction::Up) => 11 * position_factor,
						(Direction::Up, Direction::Left) | (Direction::Left, Direction::Up) => 13 * position_factor,
						_ => panic!("Both ends of trace went in the same direction"),
					};
					print_time += trace_print_time;
				}
				BoardPosition::UnknownDirection => (),
			}
		}
	}

	println!("{print_time}");

	Ok(())
}
