/// Creates a game which can be played from both sides in CLI.
/// Protocol drafting is WIP
/// As is print_side, help etc. commands
// todo:
// you cannot shuffle a 0 or 1 card deck

use std::io;
use compile_andrew_yang::core::{Protocol, Game};

fn main() {
	// let mut num_protocols = Protocol::main1().len();
	let mut p1_protocols = vec![];
	let mut p2_protocols = vec![];
	p1_protocols.push(Protocol::try_from(1).unwrap());
	p2_protocols.push(Protocol::try_from(2).unwrap());
	p2_protocols.push(Protocol::try_from(3).unwrap());
	p1_protocols.push(Protocol::try_from(4).unwrap());
	p1_protocols.push(Protocol::try_from(5).unwrap());
	p2_protocols.push(Protocol::try_from(6).unwrap());
	let mut game = Game::from_protocols(p1_protocols, p2_protocols);
	let mut input = String::new();
	while game.input_required() {
		println!("{:#?}", game);
		for resolved in &game.resolve_log {
			println!("{}", resolved);
		}
		game.resolve_log.clear();
		// game.print_turn_player_perspective();
		println!("Input options (Player {}):", game.turn_player);
		for (i, option) in game.input_options().iter().enumerate() {
			println!("{}: {}", i, option);
		}
		loop {
			input.clear();
			io::stdin().read_line(&mut input).expect("");
			match input.trim().parse::<u8>() {
				Ok(input_u8) => {
					if input_u8 <= game.num_input_options() {
						game.act(input_u8);
						break;
					} else {
						println!("Input is out of range");
					}
				},
				Err(_) => {
					println!("Could not parse input as an integer");
				}
			}
		}
	}
}
