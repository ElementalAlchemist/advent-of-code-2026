use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::read_to_string;

fn main() -> Result<(), Box<dyn Error>> {
	let mut connections = {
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

	// Lights have two, three, or four connections.
	// We look for the one most in the middle (furthest from the edges) by sorting by connection count and eliminating edges.
	while connections.len() > 1 {
		let mut nodes: Vec<u32> = connections.keys().copied().collect();
		nodes.retain(|node| connections.get(node).unwrap().len() < 4);
		for node in nodes {
			let Some(other_nodes) = connections.remove(&node) else {
				continue;
			};
			for other_node in other_nodes {
				let other_entry = connections.entry(other_node);
				if let Entry::Occupied(mut other_entry) = other_entry {
					other_entry.get_mut().remove(&node);
				}
			}
		}
	}

	assert!(connections.len() == 1);
	let center_node = *connections.keys().next().unwrap();
	println!("{center_node}");

	Ok(())
}
