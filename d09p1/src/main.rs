use std::error::Error;
use std::fs::read_to_string;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Direction {
	Up,
	Right,
	Down,
	Left,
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

	assert!(unobstructed_directions.len() >= 2);
	assert!(connected_directions.len() <= 2);

	if connected_directions.len() == 2 {
		Some((connected_directions[0], connected_directions[1]))
	} else if unobstructed_directions.len() == 2 {
		Some((unobstructed_directions[0], unobstructed_directions[1]))
	} else {
		None
	}
}

fn main() -> Result<(), Box<dyn Error>> {
	let mut mainboard: Vec<Vec<BoardPosition>> = {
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

	loop {
		let mut changed_board = false;

		for y in 0..mainboard.len() {
			for x in 0..mainboard[y].len() {
				let BoardPosition::UnknownDirection = mainboard[y][x] else {
					continue;
				};
				if let Some((direction_1, direction_2)) = connectable_direction_pair(&mainboard, x, y) {
					mainboard[y][x] = BoardPosition::ConnectDirection(direction_1, direction_2);
					changed_board = true;
				}
			}
		}

		if !changed_board {
			break;
		}
	}

	let mut print_time = 0;
	for (y, row) in mainboard.iter().enumerate() {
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
