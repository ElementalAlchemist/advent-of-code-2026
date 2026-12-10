use std::collections::{BTreeSet, HashMap};
use std::error::Error;
use std::fs::read_to_string;

#[derive(Clone, Debug)]
struct Coordinate {
	x: i32,
	y: i32,
}

impl Coordinate {
	fn new(x: i32, y: i32) -> Self {
		Self { x, y }
	}

	fn neg(&self) -> Self {
		Self { x: -self.x, y: -self.y }
	}
}

#[derive(Debug)]
struct FromInstruction {
	from: String,
	offset: Coordinate,
}

#[derive(Debug)]
enum Instruction {
	At(Coordinate),
	From(FromInstruction),
	Between(String, String),
}

fn main() -> Result<(), Box<dyn Error>> {
	let instructions = {
		let input = read_to_string("input.txt")?;

		let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();
		for instruction in input.lines() {
			let (location, instruction) = instruction
				.split_once(" is ")
				.expect("Input lines are well-formed definitions");
			let location = location.to_string();

			if let Some(coord) = instruction.strip_prefix("at ") {
				let (coord_x, coord_y) = coord.split_once(',').expect("coordinate");
				instructions
					.entry(location)
					.or_default()
					.push(Instruction::At(Coordinate::new(coord_x.parse()?, coord_y.parse()?)));
			} else if let Some((coord, other_location)) = instruction.split_once(" from ") {
				let (coord_x, coord_y) = coord.split_once(',').expect("coordinate");
				let offset = Coordinate::new(coord_x.parse()?, coord_y.parse()?);
				let from = other_location.to_string();
				instructions
					.entry(from.clone())
					.or_default()
					.push(Instruction::From(FromInstruction {
						from: location.clone(),
						offset: offset.neg(),
					}));
			} else if let Some((first_other, second_other)) = instruction.split_once(" and ") {
				let first_other = first_other
					.strip_prefix("between ")
					.expect("Between instruction starts with \"between\"");
				let first_other = first_other.to_string();
				let second_other = second_other.to_string();
				instructions
					.entry(location.clone())
					.or_default()
					.push(Instruction::Between(first_other.clone(), second_other.clone()));
			} else {
				panic!("Invalid instruction line found");
			};
		}

		instructions
	};

	let mut all_nodes: BTreeSet<String> = BTreeSet::new();
	for (node, node_instructions) in instructions.iter() {
		all_nodes.insert(node.to_string());
		for instruction in node_instructions.iter() {
			match instruction {
				Instruction::At(_) => (),
				Instruction::From(from_data) => {
					all_nodes.insert(from_data.from.clone());
				}
				Instruction::Between(node_1, node_2) => {
					all_nodes.insert(node_1.clone());
					all_nodes.insert(node_2.clone());
				}
			}
		}
	}

	let all_nodes: Vec<String> = all_nodes.into_iter().collect();
	let node_index: HashMap<String, usize> = all_nodes
		.iter()
		.enumerate()
		.map(|(index, node)| (node.clone(), index))
		.collect();

	let mut instruction_matrix: Vec<Vec<f64>> = Vec::new();
	let matrix_nodes_len = all_nodes.len();
	let matrix_x_index = matrix_nodes_len;
	let matrix_y_index = matrix_nodes_len + 1;
	let matrix_width = matrix_nodes_len + 2;

	for (node, node_instructions) in instructions.iter() {
		for instruction in node_instructions.iter() {
			match instruction {
				Instruction::At(coord) => {
					let mut matrix_row = vec![0.0; matrix_width];
					matrix_row[*node_index.get(node).unwrap()] = 1.0;
					matrix_row[matrix_x_index] = coord.x.into();
					matrix_row[matrix_y_index] = coord.y.into();
					instruction_matrix.push(matrix_row);
				}
				Instruction::From(from_data) => {
					let mut matrix_row = vec![0.0; matrix_width];
					matrix_row[*node_index.get(node).unwrap()] = 1.0;
					matrix_row[*node_index.get(&from_data.from).unwrap()] = -1.0;
					matrix_row[matrix_x_index] = from_data.offset.x.into();
					matrix_row[matrix_y_index] = from_data.offset.y.into();
					instruction_matrix.push(matrix_row);
				}
				Instruction::Between(node_1, node_2) => {
					let mut matrix_row = vec![0.0; matrix_width];
					matrix_row[*node_index.get(node).unwrap()] = -1.0;
					matrix_row[*node_index.get(node_1).unwrap()] = 0.5;
					matrix_row[*node_index.get(node_2).unwrap()] = 0.5;
					instruction_matrix.push(matrix_row);
				}
			}
		}
	}

	let mut x = 0;
	let mut y = 0;
	while x < matrix_nodes_len && y < instruction_matrix.len() {
		if instruction_matrix[y][x] == 0.0 {
			let Some(swap_matrix_row_offset) = instruction_matrix
				.iter()
				.skip(y + 1)
				.position(|matrix_row| matrix_row[x] != 0.0)
			else {
				x += 1;
				continue;
			};
			let swap_matrix_row_index = swap_matrix_row_offset + y + 1;
			instruction_matrix.swap(y, swap_matrix_row_index);
		}

		if instruction_matrix[y][x] != 1.0 {
			let divisor = instruction_matrix[y][x];
			for num in instruction_matrix[y].iter_mut() {
				*num /= divisor;
			}
		}

		let matrix_y_row = instruction_matrix[y].clone();
		for subsequent_row in instruction_matrix.iter_mut().skip(y + 1).filter(|row| row[x] != 0.0) {
			let sub_factor = subsequent_row[x];
			for (sub_x, value) in subsequent_row.iter_mut().enumerate() {
				*value -= matrix_y_row[sub_x] * sub_factor;
			}
		}

		x += 1;
		y += 1;
	}

	for y in (0..instruction_matrix.len()).rev() {
		let Some(x) = instruction_matrix[y].iter().position(|value| *value != 0.0) else {
			continue;
		};
		for earlier_y in 0..y {
			if instruction_matrix[earlier_y][x] != 0.0 {
				let sub_factor = instruction_matrix[earlier_y][x];
				for x in x..matrix_width {
					instruction_matrix[earlier_y][x] -= instruction_matrix[y][x] * sub_factor;
				}
			}
		}
	}

	let x_node_index = *node_index.get("X").unwrap();
	let x_instruction_row = instruction_matrix
		.into_iter()
		.find(|row| {
			row[x_node_index] == 1.0
				&& row[..matrix_nodes_len]
					.iter()
					.enumerate()
					.all(|(index, value)| index == x_node_index || *value == 0.0)
		})
		.expect("No result for X");

	let x_x = x_instruction_row[matrix_x_index];
	let x_y = x_instruction_row[matrix_y_index];
	println!("{x_x},{x_y}");

	Ok(())
}
