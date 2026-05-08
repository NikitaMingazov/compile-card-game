// notes:
// you cannot shuffle a 0 or 1 card deck

use std::{collections::{HashMap, HashSet, VecDeque}, fmt::Display, io};

use rand::seq::SliceRandom;

#[derive(Debug)]
#[derive(Copy, Clone, Hash, PartialEq, Eq)]
enum Protocol {
	// Main 1
	Death,
	Fire,
	Metal,
	Life,
	Psychic,
	Water,
	Darkness,
	Gravity,
	Light,
	Plague,
	Speed,
	Spirit,
	// Main 2
	Chaos,
	Clarity,
	Corruption,
	Courage,
	Fear,
	Ice,
	Luck,
	Mirror,
	Peace,
	Smoke,
	Time,
	War,
	// Auxillary 1
	Apathy,
	Hate,
	Love,
	// Auxillary 2
	Assimilation,
	Diversity,
	Unity,
}

impl Protocol {
	pub fn cards_for(protocol: Protocol) -> Vec<Card> {
		let values: [u8; 6] = match protocol {
			Protocol::Ice | Protocol::Peace | Protocol::Love => [1, 2, 3, 4, 5, 6],
			Protocol::Diversity => [0, 1, 3, 4, 5, 6],
			Protocol::Gravity | Protocol::Assimilation => [0, 1, 2, 4, 5, 6],
			Protocol::Metal | Protocol::Corruption | Protocol::Courage => [0, 1, 2, 3, 5, 6],
			_ => [0, 1, 2, 3, 4, 5],
		};
		values.iter()
			.map(|&value| Card { protocol, value })
			.collect()
	}
	pub const fn main1() -> &'static [Self] {
		const SUBSET: &[Protocol] = &[
			Protocol::Death,
			Protocol::Fire,
			Protocol::Metal,
			Protocol::Life,
			Protocol::Psychic,
			Protocol::Water,
			Protocol::Darkness,
			Protocol::Gravity,
			Protocol::Light,
			Protocol::Plague,
			Protocol::Speed,
			Protocol::Spirit,
		];
		SUBSET
	}
	pub const fn main2() -> &'static [Self] {
		const SUBSET: &[Protocol] = &[
			Protocol::Chaos,
			Protocol::Clarity,
			Protocol::Corruption,
			Protocol::Courage,
			Protocol::Fear,
			Protocol::Ice,
			Protocol::Luck,
			Protocol::Mirror,
			Protocol::Peace,
			Protocol::Smoke,
			Protocol::Time,
			Protocol::War,
		];
		SUBSET
	}
	pub const fn aux1() -> &'static [Self] {
		const SUBSET: &[Protocol] = &[Protocol::Apathy, Protocol::Hate, Protocol::Love];
		SUBSET
	}
	pub const fn aux2() -> &'static [Self] {
		const SUBSET: &[Protocol] = &[Protocol::Assimilation, Protocol::Diversity, Protocol::Unity];
		SUBSET
	}
}

impl Display for Protocol {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.as_str())
	}
}

impl TryFrom<u8> for Protocol {
	type Error = ();
	fn try_from(idx: u8) -> Result<Self, Self::Error> {
		match idx {
			// Main 1
			0 => Ok(Protocol::Death),
			1 => Ok(Protocol::Fire),
			2 => Ok(Protocol::Metal),
			3 => Ok(Protocol::Life),
			4 => Ok(Protocol::Psychic),
			5 => Ok(Protocol::Water),
			6 => Ok(Protocol::Darkness),
			7 => Ok(Protocol::Gravity),
			8 => Ok(Protocol::Light),
			9 => Ok(Protocol::Plague),
			10 => Ok(Protocol::Speed),
			11 => Ok(Protocol::Spirit),
			// Main 2
			12 => Ok(Protocol::Chaos),
			13 => Ok(Protocol::Clarity),
			14 => Ok(Protocol::Corruption),
			15 => Ok(Protocol::Courage),
			16 => Ok(Protocol::Fear),
			17 => Ok(Protocol::Ice),
			18 => Ok(Protocol::Luck),
			19 => Ok(Protocol::Mirror),
			20 => Ok(Protocol::Peace),
			21 => Ok(Protocol::Smoke),
			22 => Ok(Protocol::Time),
			23 => Ok(Protocol::War),
			// Auxiliary 1
			24 => Ok(Protocol::Apathy),
			25 => Ok(Protocol::Hate),
			26 => Ok(Protocol::Love),
			// Auxiliary 2
			27 => Ok(Protocol::Assimilation),
			28 => Ok(Protocol::Diversity),
			29 => Ok(Protocol::Unity),
			_ => Err(()),
		}
	}
}

impl From<Protocol> for u8 {
	fn from(protocol: Protocol) -> u8 {
		match protocol {
			// Main 1
			Protocol::Death => 0,
			Protocol::Fire => 1,
			Protocol::Metal => 2,
			Protocol::Life => 3,
			Protocol::Psychic => 4,
			Protocol::Water => 5,
			Protocol::Darkness => 6,
			Protocol::Gravity => 7,
			Protocol::Light => 8,
			Protocol::Plague => 9,
			Protocol::Speed => 10,
			Protocol::Spirit => 11,
			// Main 2
			Protocol::Chaos => 12,
			Protocol::Clarity => 13,
			Protocol::Corruption => 14,
			Protocol::Courage => 15,
			Protocol::Fear => 16,
			Protocol::Ice => 17,
			Protocol::Luck => 18,
			Protocol::Mirror => 19,
			Protocol::Peace => 20,
			Protocol::Smoke => 21,
			Protocol::Time => 22,
			Protocol::War => 23,
			// Auxiliary 1
			Protocol::Apathy => 24,
			Protocol::Hate => 25,
			Protocol::Love => 26,
			// Auxiliary 2
			Protocol::Assimilation => 27,
			Protocol::Diversity => 28,
			Protocol::Unity => 29,
		}
	}
}
// TODO: inverse test

impl Protocol {
	fn as_str(&self) -> &'static str {
		match self {
			// Main 1
			Protocol::Death => "Death",
			Protocol::Fire => "Fire",
			Protocol::Metal => "Metal",
			Protocol::Life => "Life",
			Protocol::Psychic => "Psychic",
			Protocol::Water => "Water",
			Protocol::Darkness => "Darkness",
			Protocol::Gravity => "Gravity",
			Protocol::Light => "Light",
			Protocol::Plague => "Plague",
			Protocol::Speed => "Speed",
			Protocol::Spirit => "Spirit",
			// Main 2
			Protocol::Chaos => "Chaos",
			Protocol::Clarity => "Clarity",
			Protocol::Corruption => "Corruption",
			Protocol::Courage => "Courage",
			Protocol::Fear => "Fear",
			Protocol::Ice => "Ice",
			Protocol::Luck => "Luck",
			Protocol::Mirror => "Mirror",
			Protocol::Peace => "Peace",
			Protocol::Smoke => "Smoke",
			Protocol::Time => "Time",
			Protocol::War => "War",
			// Auxiliary 1
			Protocol::Apathy => "Apathy",
			Protocol::Hate => "Hate",
			Protocol::Love => "Love",
			// Auxiliary 2
			Protocol::Assimilation => "Assimilation",
			Protocol::Diversity => "Diversity",
			Protocol::Unity => "Unity",
		}
	}
}

#[derive(Debug)]
#[derive(Copy, Clone, Hash, PartialEq, Eq)]
struct Card {
	protocol: Protocol,
	value: u8,
}

impl Card {
	fn new(protocol: Protocol, value: u8) -> Self {
		Self { protocol, value }
	}
	fn c1_is_start_trigger(&self) -> bool {
		match self.protocol {
			Protocol::Death => return self.value == 1,
			Protocol::Clarity => return self.value == 1,
			Protocol::Corruption => return self.value == 0,
			Protocol::Courage => return self.value == 0,
			Protocol::Unity => return self.value == 1,
			_ => return false,
		}
	}
	fn c1_is_end_trigger(&self) -> bool {
		match self.protocol {
			Protocol::Life => return self.value == 0,
			Protocol::Corruption => return self.value == 6,
			Protocol::Courage => return self.value == 6,
			Protocol::Ice => return self.value == 3,
			Protocol::Diversity => return self.value == 6,
			Protocol::Unity => return self.value == 4,
			_ => return false,
		}
	}
	fn c3_is_start_trigger(&self) -> bool {
		match self.protocol {
			Protocol::Psychic => return self.value == 1,
			Protocol::Spirit => return self.value == 1,
			Protocol::Chaos => return self.value == 3,
			_ => return false,
		}
	}
	fn c3_is_end_trigger(&self) -> bool {
		match self.protocol {
			Protocol::Fire => return self.value == 3,
			Protocol::Psychic => return self.value == 4,
			Protocol::Light => return self.value == 1,
			Protocol::Plague => return self.value == 4,
			Protocol::Speed => return self.value == 3,
			Protocol::Courage => return self.value == 0 || self.value == 2 || self.value == 3,
			Protocol::Mirror => return self.value == 1,
			Protocol::Peace => return self.value == 1,
			Protocol::Love => return self.value == 1,
			Protocol::Assimilation => return self.value == 1 || self.value == 6,
			Protocol::Diversity => return self.value == 1,
			_ => return false,
		}
	}
}

impl Display for Card {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}{}", self.protocol, self.value)
	}
}

#[derive(Debug)]
struct Deck(Vec<Card>);
impl Deck {
	fn from_protocols(protocols: Vec<Protocol>) -> Self {
		if protocols.len() != 3 { panic!(); }
		let mut deck = Self::new_empty();
		for protocol in protocols {
			for card in Protocol::cards_for(protocol) {
				deck.append(card);
			}
		}
		deck.shuffle();
		deck
	}
	fn new_empty() -> Self {
		Self(Vec::new())
	}
	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
	fn append(&mut self, card: Card) {
		self.0.push(card);
	}
	fn shuffle(&mut self) {
		let mut rng = rand::rng();
		self.0.shuffle(&mut rng);
	}
	fn draw(&mut self) -> Option<Card> {
		self.0.pop()
	}
}

// impl From<Vec<Protocol>> for Deck {
// }

#[derive(Debug)]
struct Hand(Vec<Card>);
impl Hand {
	fn new() -> Self {
   		Self(Vec::new())
	}
	fn append(&mut self, card: Card) {
		self.0.push(card);
	}
	fn len(&self) -> usize {
		self.0.len()
	}
	fn take(&mut self, card_idx: u8) -> Card {
		self.0.remove(card_idx as usize)
	}
}

// type CardFace = Option<NonZeroU8>;
#[derive(Debug, PartialEq, Clone, Copy)]
enum CardFace {
	FaceUp,
	/// The value is a key in an infoset
	FaceDown(u8),
}

// struct FaceDown {
// 	card: Card,
// 	public_info_index: u8,
// }

// enum FacedCard {
// 	FaceUp(Card),
// 	FaceDown(FaceDown),
// }

#[derive(Debug, Clone, Copy)]
struct PlayedCard {
	card: Card,
	face: CardFace,
}

impl Display for PlayedCard {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self.face {
			CardFace::FaceUp => write!(f, "FACEUP_{}", self.card),
			CardFace::FaceDown(_) => write!(f, "FACEDOWN_{}", self.card),
		}
	}
}

#[derive(Debug)]
struct Stack(Vec<PlayedCard>);
impl Stack {
	fn new() -> Self {
		Self(Vec::new())
	}
	fn push(&mut self, card: PlayedCard) {
		self.0.push(card);
	}
	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
	/// Panics if stack is empty
	fn pop(&mut self) -> PlayedCard {
		let played_card = self.0.pop().unwrap();
		played_card
	}
	/// Panics if stack is empty
	fn peek(&self) -> Option<PlayedCard> {
		self.0.last().cloned()
	}
}

#[derive(Debug)]
struct Player {
	stacks: [Stack; 3],
	line_protocols: [(Protocol, bool); 3], // bool for compiled or not
	hand: Hand,
	deck: Deck,
	trash: Vec<Card>,
	has_control: bool,
}

impl Player {
	fn from_protocols(protocols: Vec<Protocol>) -> Self {
		let mut new_player = Self {
			stacks: [Stack::new(), Stack::new(), Stack::new()],
			line_protocols: [(protocols[0], false), (protocols[1], false), (protocols[2], false)],
			hand: Hand::new(),
			deck: Deck::from_protocols(protocols),
			trash: Vec::new(),
			has_control: false,
		};
		new_player.refresh();
		new_player
	}
	fn refresh(&mut self) {
		while self.hand.len() < 5 {
			if !self.deck.is_empty() || !self.trash.is_empty() {
				self.draw();
			} else {
				break;
			}
		}
	}
	/// Draws a card from the player's deck into their hand, replenishing deck from discard if empty.
	/// Is a no-op if both deck and discard are empty.
	fn draw(&mut self) {
		if !self.deck.is_empty() {
			self.hand.append(self.deck.draw().unwrap());
		} else if !self.trash.is_empty() {
			self.recycle_trash();
			self.hand.append(self.deck.draw().unwrap());
		}
	}
	fn recycle_trash(&mut self) {
		for card in &self.trash {
			self.deck.append(*card);
		}
		self.trash.clear();
	}
}

#[derive(Debug, Clone)]
struct ActiveEffect {
	/// The card whose effect this is.
	card: Card,
	/// The command within the card.
	command: u8,
	/// The sentence within the command.
	sentence: u8,
	/// Metadata from previous sentences.
	state: [u8; 3],
	// state: HashMap<String, String>,
}

// todo: add checks with a const map of cards to values
impl ActiveEffect {
	fn new(card: Card, effect_box: u8) -> Self {
		Self {
			card,
			command: effect_box,
			sentence: 0,
			state: [0; 3],
		}
	}
	fn step(&mut self) {
		self.sentence += 1;
	}
	fn log_state(&mut self, state: u8) {
		self.state[self.sentence as usize] = state;
	}
	fn is_optional(&self) -> bool {
		false
	}
}

/// Stages of the game within which an input is expected
#[derive(Debug, PartialEq, Clone)]
enum InputPhase {
	Start,
	Compile,
	Refresh,
	PlayCard,
	CheckCache,
	End,
	GameOver,
}

impl InputPhase {
	fn as_str(&self) -> &'static str {
		match self {
			Self::Start => "Start",
			Self::Compile => "Compile",
			Self::Refresh => "Refresh",
			Self::PlayCard => "PlayCard",
			Self::End => "End",
			Self::CheckCache => "CheckCache",
			Self::GameOver => "GameOver",
		}
	}
}

impl Display for InputPhase {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.as_str())
	}
}

#[derive(Debug, Clone)]
enum RuleAction {
	/// Line to compile in
	Compile,
	/// Whether to refresh
	Refresh,
	/// Which card to play
	PlayCard,
	/// During Clear Cache (is not a discard trigger)
	Discard,
	/// Start/End queues
	EffectOrder,
}

#[derive(Debug, Clone)]
enum InputOrigin {
	CardEffect(ActiveEffect),
	GameRule(RuleAction),
}

#[derive(Debug, Clone)]
struct Input {
	stage: u8,
	state: [u8; 3], // inputs from earlier stages
	origin: InputOrigin,
	player: u8,
}

impl Input {
	fn new(origin: InputOrigin, player: u8) -> Self {
		Self {
			stage: 0,
			state: [0; 3],
			origin,
			player,
		}
	}
	fn step(&mut self, state: u8) {
		self.state[self.stage as usize] = state;
		self.stage += 1;
	}
}

#[derive(Debug, Clone)]
enum TriggerType {
	Draw,
	Discard,
	Refresh,
	Destroy,
	ClearCache,
}

#[derive(Debug)]
struct Trigger {
	trigger_type: TriggerType,
	player: u8,
}

#[derive(Debug, Clone)]
enum Event {
	Input(Input),
	Commit((PlayedCard, u8)),
	PlaceCard((PlayedCard, u8)),
	Effect(ActiveEffect),
	PhaseChange(InputPhase),
	Trigger(TriggerType),
}

#[derive(Debug)]
struct QueuedEvent {
	event_type: Event,
	player: u8,
}

#[derive(Debug)]
struct Game {
	players: [Player; 2],
	pub turn_player: u8,
	input_phase: InputPhase,
	event_stack: Vec<QueuedEvent>,
	live_start_triggers: HashSet<Card>,
	live_end_triggers: HashSet<Card>,
	pub resolve_log: VecDeque<String>,
	// simplifies logic, does not add new info
	visible_c1s: HashMap<Card, u8>, // stack idx
	visible_c3s: HashMap<Card, u8>, // p0: [0, 1, 2], p1: [3, 4, 5]
}

impl Game {
	pub fn from_protocols(p1_protocols: Vec<Protocol>, p2_protocols: Vec<Protocol>) -> Self {
		let p1 = Player::from_protocols(p1_protocols);
		let p2 = Player::from_protocols(p2_protocols);
		let mut game = Self {
			players: [p1, p2],
			turn_player: 0,
			input_phase: InputPhase::Start,
			event_stack: Vec::new(),
			live_start_triggers: HashSet::new(),
			live_end_triggers: HashSet::new(),
			resolve_log: VecDeque::new(),
			visible_c1s: HashMap::new(),
			visible_c3s: HashMap::new(),
		};
		game.change_phase(InputPhase::Start, 0);
		game.resolve_until_input();
		game
	}

	pub fn num_input_options(&self) -> u8 {
		return self.input_options().len().try_into().expect("");
		// if self.input_required() {
		// 	let input = self.peek_input();
		// 	match &input.origin {
		// 		InputOrigin::GameRule(action) => {
		// 				match action {
		// 					RuleAction::EffectOrder => {
		// 						// todo: on discard/draw
		// 						match self.input_phase {
		// 							InputPhase::Start => {
		// 								return self.live_start_triggers.len().try_into().expect("");
		// 							},
		// 							InputPhase::End => {
		// 								return self.live_end_triggers.len().try_into().expect("");
		// 							},
		// 							_ => unreachable!()
		// 						}
		// 					}
		// 					RuleAction::Compile => {
		// 						let compile_options = self.compile_options();
		// 						let count = compile_options.iter().filter(|b| **b).count();
		// 						return count.try_into().expect("");
		// 					},
		// 					RuleAction::Refresh => return 2,
		// 					RuleAction::Discard => {
		// 						return self.players[self.turn_player as usize].hand.len().try_into().expect("");
		// 					},
		// 					RuleAction::PlayCard => {
		// 						match input.stage {
		// 							0 => return self.players[self.turn_player as usize].hand.len().try_into().expect(""),
		// 							1 => {
		// 								let card_idx = input.state[0] as usize;
		// 								let card = self.players[self.turn_player as usize].hand.0[card_idx];
		// 								let faceup = PlayedCard{ card, face: CardFace::FaceUp };
		// 								if self.stack_options_for_play(faceup, self.turn_player).len() > 0 {
		// 									return 2;
		// 								} else {
		// 									return 1;
		// 								}
		// 							},
		// 							2 => {
		// 								let card_idx = input.state[0] as usize;
		// 								let card = self.players[self.turn_player as usize].hand.0[card_idx];
		// 								let face = match input.state[1] {
		// 									0 => CardFace::FaceDown(0),
		// 									1 => CardFace::FaceUp,
		// 									_ => unreachable!()
		// 								};
		// 								let played_card = PlayedCard{ card, face };
		// 								return self.stack_options_for_play(played_card, self.turn_player).len().try_into().expect("");
		// 							},
		// 							_ => unreachable!()
		// 						}
		// 					},
		// 				}
		// 			},
		// 		InputOrigin::CardEffect(effect) => {
		// 			todo!();
		// 		}
		// 	}
		// }
		// unreachable!();
	}
	pub fn input_options(&self) -> Vec<String> {
		// let mut options = Vec::new();
		if self.input_required() {
			let input = self.peek_input();
			match input.origin {
				InputOrigin::GameRule(action) => {
					match action {
						RuleAction::EffectOrder => {
							// todo: on discard/draw
							match self.input_phase {
								InputPhase::Start => {
									return self.live_start_triggers.iter()
										.map(|&card| format!("activate {}", card))
										.collect();
								},
								InputPhase::End => {
									return self.live_end_triggers.iter()
										.map(|&card| format!("activate {}", card))
										.collect();
								},
								_ => unreachable!()
							}
						}
						RuleAction::Compile => {
							let compile_options = self.compile_options();
							return compile_options.iter()
								.enumerate()
								.filter(|(_, p)| **p)
								.map(|(i, _)| self.players[self.turn_player as usize].line_protocols[i].0)
								.map(|protocol| format!("compile {}", protocol))
								.collect();
						},
						RuleAction::Refresh => return vec!["Do not Refresh".into(), "Refresh".into()],
						RuleAction::Discard => {
							return self.players[self.turn_player as usize].hand.0.iter()
								.map(|card| format!("Discard {}", card))
								.collect();
						},
						RuleAction::PlayCard => {
							match input.stage {
								0 => return self.players[self.turn_player as usize].hand.0.iter()
									.map(|card| format!("Play {}", card))
									.collect(),
								1 => {
									let card_idx = input.state[0] as usize;
									let card = self.players[self.turn_player as usize].hand.0[card_idx];
									let faceup = PlayedCard{ card, face: CardFace::FaceUp };
									if self.stack_options_for_play(faceup, self.turn_player).len() > 0 {
										return vec!["Play Face-Down".into(), "Play Face-Up".into()];
									} else {
										return vec!["Play Face-Down".into()];
									}
								},
								2 => {
									let card_idx = input.state[0] as usize;
									let card = self.players[self.turn_player as usize].hand.0[card_idx];
									let face = match input.state[1] {
										0 => CardFace::FaceDown(0),
										1 => CardFace::FaceUp,
										_ => unreachable!()
									};
									let played_card = PlayedCard{ card, face };
									return self.stack_options_for_play(played_card, self.turn_player).iter()
										.map(|stack_idx| format!("Play into stack {}", stack_idx))
										.collect();
								},
								_ => unreachable!()
							}
						},
					}
				},
				InputOrigin::CardEffect(effect) => {
					todo!("{}\n", effect.card);
				}
			}
		}
		unreachable!()
	}

	fn stack_belongs_to_current(&self, stack_idx: u8) -> bool {
		stack_idx < 3 && self.turn_player == 0 || stack_idx >= 3 && self.turn_player == 1
	}
	/// Selected player draws from their deck.
	fn draw(&mut self, player: u8) {
		self.players[player as usize].draw();
		self.event_stack.push(QueuedEvent{ event_type: Event::Trigger(TriggerType::Draw), player });
	}
	/// Selected player draws from their deck N times.
	fn draw_n(&mut self, player: u8, n: u8) {
		for _ in 0..n {
			self.players[player as usize].draw();
		}
		self.event_stack.push(QueuedEvent{ event_type: Event::Trigger(TriggerType::Draw), player });
	}
	/// Selected player draws from the opponent's deck.
	fn opposite_draw(&mut self, player: u8) {
		if let Some(drawn_card) = self.players[1 - player as usize].deck.draw() {
			self.players[player as usize].hand.append(drawn_card);
			self.event_stack.push(QueuedEvent{ event_type: Event::Trigger(TriggerType::Draw), player });
		} else {
			self.players[1 - player as usize].recycle_trash();
			if let Some(drawn_card) = self.players[1 - player as usize].deck.draw() {
				self.players[player as usize].hand.append(drawn_card);
				self.event_stack.push(QueuedEvent{ event_type: Event::Trigger(TriggerType::Draw), player });
			}
		}
	}
	fn stack_belongs_to_player(stack_idx: u8, player: u8) -> bool {
		stack_idx < 3 && player == 0 || stack_idx >= 3 && player == 1
	}
	fn stack_options_for_play(&self, card_with_face: PlayedCard, player_idx: u8) -> Vec<u8> {
		let mut options = if player_idx == 0 { vec![0, 1, 2] } else { vec![3, 4, 5] };
		let original = options.clone();
		match card_with_face.face {
			CardFace::FaceDown(_) => {
				if let Some(&metal0_stack) = self.visible_c1s.get(&Card::new(Protocol::Metal, 0)) {
					if !Self::stack_belongs_to_player(metal0_stack, player_idx) {
						let line = metal0_stack as usize % 3;
						options.retain(|&x| x != original[line]);
					}
				}
				if let Some(&plague0_stack) = self.visible_c1s.get(&Card::new(Protocol::Plague, 0)) {
					if !Self::stack_belongs_to_player(plague0_stack, player_idx) {
						let line = plague0_stack as usize % 3;
						options.retain(|&x| x != original[line]);
					}
				}
				return options;
			},
			CardFace::FaceUp => {
				let card = card_with_face.card;
				if card == Card::new(Protocol::Corruption, 0) {
					let mut all_stacks = vec![0, 1, 2, 3, 4, 5];
					if let Some(&plague0_stack) = self.visible_c1s.get(&Card::new(Protocol::Plague, 0)) {
						if !Self::stack_belongs_to_player(plague0_stack, player_idx) {
							let line = plague0_stack as usize % 3;
							all_stacks.retain(|&x| x != original[line]);
						}
					}
					return all_stacks;
				}
				let mut spirit1_active = false;
				if let Some(&spirit1_stack) = self.visible_c1s.get(&Card::new(Protocol::Spirit, 1)) {
					if Self::stack_belongs_to_player(spirit1_stack, player_idx) {
						spirit1_active = true;
					}
				}
				if !spirit1_active {
					let target_protocol = card.protocol;
					let mut protocol_idx = None;
					for player in &self.players {
						for (i, (protocol, _)) in player.line_protocols.iter().enumerate() {
							if *protocol == target_protocol {
								// player 1's protocols are in 3..=5
								protocol_idx = Some(i + 3*player_idx as usize);
							}
						}
					}
					let protocol_idx = protocol_idx.expect("Protocol is in play");
					options.retain(|&x| x == protocol_idx.try_into().expect(""));
				}
				if let Some(&plague0_stack) = self.visible_c1s.get(&Card::new(Protocol::Plague, 0)) {
					if !Self::stack_belongs_to_player(plague0_stack, player_idx) {
						let line = plague0_stack as usize % 3;
						options.retain(|&x| x != original[line]);
					}
				}
			},
		}
		options
	}
	/// Compiles the selected stack.
	fn compile(&mut self, line_idx: u8) {
		let player_idx = if line_idx < 3 { 0 } else { 1 };
		let stack_protocol = self.players[player_idx as usize].line_protocols[line_idx as usize];
		// send line to trash
		self.trigger_effect(Card::new(Protocol::Speed, 2), 1, self.turn_player);
		for player in &mut self.players {
			for stack in &mut player.stacks {
				while !stack.is_empty() {
					player.trash.push(stack.pop().card);
				}
			}
		}
		if !stack_protocol.1 {
			// mark as compiled
			self.players[player_idx as usize].line_protocols[line_idx as usize].1 = true;
			// check for game over
			let compiled_count = self.players[player_idx as usize].line_protocols.iter()
				.map(|(_, compiled)| compiled)
				.filter(|compiled| **compiled)
				.count();
			if compiled_count == 3 { self.input_phase = InputPhase::GameOver }
		} else { // draw from opponent if recompiled
			self.opposite_draw(player_idx);
		}
	}
	fn clear_cache_discard(&mut self, card_idx: u8, player: u8) {
		let card = self.players[player as usize].hand.take(card_idx);
		self.players[player as usize].trash.push(card);
	}
	fn discard(&mut self, card_idx: u8, player: u8) {
		let card = self.players[player as usize].hand.take(card_idx);
		self.players[player as usize].trash.push(card);
		self.event_stack.push(QueuedEvent { event_type: Event::Trigger(TriggerType::Discard), player });
	}

	/// Indicates that the condition for a command has been triggered.
	fn trigger_effect(&mut self, card: Card, command: u8, triggered_by_player: u8) {
		self.event_stack.push(QueuedEvent {
			event_type: Event::Effect(ActiveEffect {
				card,
				command,
				sentence: 0,
				state: [0; 3],
			}),
			player: triggered_by_player
		});
		// match command {
		// 	1 => {
		// 		match card.protocol {
		// 			Protocol::Speed => {
		// 				match card.value {
		// 					1 => {
		// 						if let Some(&speed1_stack) = self.visible_c1s.get(&card) {
		// 							if self.stack_belongs_to_current(speed1_stack) {
		// 								self.draw(self.turn_player);
		// 							}
		// 						}
		// 					},
		// 					_ => todo!(),
		// 				}
		// 			},
		// 			_ => todo!(),
		// 		}
		// 	},
		// 	2 => {},
		// 	3 => {},
		// 	_ => unreachable!()
		// }
	}
	fn refresh(&mut self, player: u8) {
		self.players[player as usize].refresh();
		self.event_stack.push(QueuedEvent{ event_type: Event::Trigger(TriggerType::Refresh), player });
		// self.trigger_effect(Card::new(Protocol::War, 0), 1, player);
		// self.trigger_effect(Card::new(Protocol::War, 1), 1, player);
		// self.trigger_effect(Card::new(Protocol::Assimilation, 1), 1, player);
	}
	fn queue_input(&mut self, origin: InputOrigin, player: u8) {
		self.event_stack.push(QueuedEvent {
			event_type: Event::Input(Input::new(
				origin,
				player,
			)),
			player
		});
	}

	fn input_required(&self) -> bool {
		if let Some(event) = self.event_stack.last() {
			if let Event::Input(_) = event.event_type {
				true
			} else {
				false
			}
		} else {
			false
		}
	}
	fn pop_input(&mut self) -> Input {
		if let Event::Input(input) = self.event_stack.pop().unwrap().event_type {
			input
		} else {
			panic!();
		}
	}
	fn peek_input(&self) -> Input {
		if let Event::Input(input) = self.event_stack.last().unwrap().event_type.clone() {
			input
		} else {
			panic!();
		}
	}

	/// pushes the new phase to the event stack
	fn push_new_phase(&mut self, new_phase: InputPhase, player: u8) {
		self.event_stack.push(QueuedEvent {
			event_type: Event::PhaseChange(new_phase),
			player: player
		});
	}

	fn change_phase(&mut self, new_phase: InputPhase, player: u8) {
		self.turn_player = player;
		match new_phase {
			InputPhase::Start => {
				self.push_new_phase(InputPhase::Compile, self.turn_player);
				// being in Start with this set empty means it hasn't been initialised
				// otherwise when it was empty, the turn would've moved
				if self.live_start_triggers.is_empty() {
					for card in self.visible_c1s.keys() {
						if self.stack_belongs_to_current(*self.visible_c1s.get(card).unwrap()) {
							if card.c1_is_start_trigger() {
								self.live_start_triggers.insert(*card);
							}
						}
					}
					// edgecase if both c1 and c3 are start triggers
					// currently no such cards exist
					for card in self.visible_c3s.keys() {
						if self.stack_belongs_to_current(*self.visible_c3s.get(card).unwrap()) {
							if card.c3_is_start_trigger() {
								self.live_start_triggers.insert(*card);
							}
						}
					}
				}
				match self.live_start_triggers.len() {
					0 => (),
					1 => {
						let card = *self.live_start_triggers.iter().nth(0).unwrap();
						let c1_else_c3 = self.visible_c1s.contains_key(&card);
						let command = if c1_else_c3 { 1 } else { 3 };
						self.trigger_effect(card, command, self.turn_player);
					},
					_ => {
						self.queue_input(InputOrigin::GameRule(RuleAction::EffectOrder), self.turn_player);
					}
				}
			},
			InputPhase::Compile => {
				let options = self.compile_options();
				match options.iter().filter(|&can_compile| *can_compile).count() {
					0 => self.push_new_phase(InputPhase::Refresh, self.turn_player),
					1 => {
						self.push_new_phase(InputPhase::CheckCache, self.turn_player);
						let line_idx = options.iter().position(|b| *b).unwrap();
						let stack_idx = line_idx + self.turn_player as usize;
						let stack_idx = stack_idx.try_into().expect("");
						self.compile(stack_idx);
					},
					_ => {
						self.push_new_phase(InputPhase::CheckCache, self.turn_player);
						self.queue_input(InputOrigin::GameRule(RuleAction::Compile), self.turn_player);
					}
				}
			},
			InputPhase::Refresh => {
				let hand_size = self.players[self.turn_player as usize].hand.len();
				match hand_size {
					0 => { // must refresh
						self.push_new_phase(InputPhase::CheckCache, self.turn_player);
						self.players[self.turn_player as usize].refresh();
					},
					1..=4 => {
						// phase change is done when resolving the refresh action
						self.queue_input(
							InputOrigin::GameRule(RuleAction::Refresh),
							self.turn_player
						);
					},
					5.. => { // cannot refresh
						self.push_new_phase(InputPhase::PlayCard, self.turn_player);
					}
				}
			},
			InputPhase::PlayCard => {
				self.push_new_phase(InputPhase::CheckCache, self.turn_player);
				self.queue_input(InputOrigin::GameRule(RuleAction::PlayCard), self.turn_player);
			},
			InputPhase::CheckCache => {
				self.push_new_phase(InputPhase::End, self.turn_player);
				let hand_len = self.players[self.turn_player as usize].hand.len();
				if hand_len > 5 {
					// self.trigger_effect(Card::new(Protocol::Speed, 1), 1, self.turn_player);
					self.event_stack.push(QueuedEvent {
						event_type: Event::Trigger(TriggerType::ClearCache),
						player: self.turn_player
					});
					for _ in 5..hand_len {
						self.queue_input(InputOrigin::GameRule(RuleAction::Discard), self.turn_player);
					}
				}
			},
			InputPhase::End => {
				self.push_new_phase(InputPhase::Start, 1 - self.turn_player);
				// being in End with this set empty means it hasn't been initialised
				// otherwise when it was empty, the turn would've moved
				if self.live_end_triggers.is_empty() {
					for card in self.visible_c1s.keys() {
						if self.stack_belongs_to_current(*self.visible_c1s.get(card).unwrap()) {
							if card.c1_is_end_trigger() {
								self.live_end_triggers.insert(*card);
							}
						}
					}
				}
				// edgecase if both c1 and c3 are end triggers
				// currently no such cards exist
				for card in self.visible_c3s.keys() {
					if self.stack_belongs_to_current(*self.visible_c3s.get(card).unwrap()) {
						if card.c3_is_end_trigger() {
							self.live_end_triggers.insert(*card);
						}
					}
				}
				match self.live_end_triggers.len() {
					0 => (),
					1 => {
						let card = *self.live_end_triggers.iter().nth(0).unwrap();
						let c1_else_c3 = self.visible_c1s.contains_key(&card);
						let command = if c1_else_c3 { 1 } else { 3 };
						self.trigger_effect(card, command, self.turn_player);
					},
					_ => {
						self.queue_input(
							InputOrigin::GameRule(RuleAction::EffectOrder),
							self.turn_player
						);
					}
				}
			},
			InputPhase::GameOver => return,
		}
	}

	fn player_has_passive(&self, player: u8, card: Card, command: u8) -> bool {
		match command {
			1 => {
				if let Some(&stack_idx) = self.visible_c1s.get(&card) {
					if Self::stack_belongs_to_player(stack_idx, player) {
						return true;
					}
				}
			},
			3 => {
				if let Some(&stack_idx) = self.visible_c3s.get(&card) {
					if Self::stack_belongs_to_player(stack_idx, player) {
						return true;
					}
				}
			},
			_ => unreachable!()
		}
		false
	}

	// (card, command)
	fn live_trigger_set(&self, trigger_type: TriggerType, triggered_by_player: u8) -> Vec<(Card, u8)> {
		macro_rules! append_if_live {
			($self:expr, $options:expr, $player:expr, $protocol:expr, $value:expr, $command:expr) => {{
				let card = Card::new($protocol, $value);
				if $self.player_has_passive($player, card, $command) {
					$options.push((card, $command));
				}
			}};
		}
		let mut options = vec![];
		match trigger_type {
			TriggerType::Destroy => {
				todo!();
			},
			TriggerType::Draw => {
				todo!();
			},
			TriggerType::ClearCache => {
				append_if_live!(self, options, triggered_by_player, Protocol::Speed, 1, 1);
			},
			TriggerType::Discard => {
				append_if_live!(self, options, 1 - triggered_by_player, Protocol::Speed, 1, 1);
			},
			TriggerType::Refresh => {
				append_if_live!(self, options, triggered_by_player, Protocol::War, 1, 1);
				append_if_live!(self, options, 1 - triggered_by_player, Protocol::War, 2, 3);
				append_if_live!(self, options, 1 - triggered_by_player, Protocol::Assimilation, 1, 3);
				append_if_live!(self, options, triggered_by_player, Protocol::Assimilation, 1, 3);
			},
		}
		options
	}

	/// triggering commit effects
	fn commit(&mut self, played_card: PlayedCard, stack_idx: u8, player: u8) {
		let owned_by = if stack_idx < 3 { 0 } else { 1 };
		let line = stack_idx % 3;
		let stack =	&mut self.players[owned_by].stacks[line as usize];
		if !stack.is_empty() {
			let top = stack.peek().unwrap();
			if top.face == CardFace::FaceUp {
				if top.card == Card::new(Protocol::Metal, 6) {
					self.event_stack.push(QueuedEvent { event_type: Event::Effect(ActiveEffect::new(Card::new(Protocol::Metal, 6), 1)), player });
					self.event_stack.push(QueuedEvent { event_type: Event::Commit((played_card, stack_idx)), player });
					return;
				}
			}
		}
		self.event_stack.push(QueuedEvent { event_type: Event::PlaceCard((played_card, stack_idx)), player });
	}

	/// inserting commited card into board
	fn place_card(&mut self, played_card: PlayedCard, stack_idx: u8, player: u8) {
		let owned_by = if stack_idx < 3 { 0 } else { 1 };
		let line = stack_idx % 3;
		let stack =	&mut self.players[owned_by].stacks[line as usize];
		if !stack.is_empty() {
			let top = stack.peek().unwrap();
			if self.visible_c3s.contains_key(&top.card) {
				self.visible_c3s.remove(&top.card);
			}
		}
		stack.push(played_card);
		if played_card.face == CardFace::FaceUp {
			self.visible_c1s.insert(played_card.card, stack_idx);
			self.visible_c3s.insert(played_card.card, stack_idx);
		}
		// command 2 (gets resolved to noop if card has none)
		self.event_stack.push(QueuedEvent { event_type: Event::Effect(ActiveEffect::new(played_card.card, 2)), player });
	}

	fn push_effect_input(&mut self, effect: ActiveEffect, player: u8) {
		self.event_stack.push( QueuedEvent { event_type: Event::Input(Input::new(InputOrigin::CardEffect(effect), player)), player });
	}

	fn flip_top(&mut self, stack_idx: u8) {
		let stack = self.stack_at_mut(stack_idx);
	}

	fn stack_at_mut(&mut self, stack_idx: u8) -> &mut Stack {
		let player = if stack_idx <= 2 { 0 } else { 1 };
		let stack_offset = stack_idx as usize % 3;
		&mut self.players[player].stacks[stack_offset]
	}
	fn stack_at(&self, stack_idx: u8) -> &Stack {
		let player = if stack_idx <= 2 { 0 } else { 1 };
		let line = (stack_idx % 3) as usize;
		&self.players[player].stacks[line]
	}

	fn nth_nonempty_stack(&self, offset: u8) -> u8 {
		let mut i = 0;
		for _ in 0..offset {
			// if current is empty, find next nonempty
			while let None = self.stack_at(i).peek() {
				i += 1;
			}
		}
		if i >= 6 { panic!("{}th nonempty stack does not exist", offset); }
		i
	}

	/// Does the effect mutation upon the game state
	fn execute_effect(&mut self, effect: ActiveEffect, player: u8, input: Option<u8>) {
		match effect.card {
			Card { protocol: Protocol::Life, value: 1 } => {
				debug_assert!(effect.command == 2);
				self.flip_top(self.nth_nonempty_stack(input.unwrap()));
			},
			_ => unreachable!()
		}
	}

	/// If an effect requires input, input is requested (use_input will do execution).
	/// Otherwise, executes the effect.
	fn resolve_effect(&mut self, mut effect: ActiveEffect, player: u8) {
		match effect.card {
			Card { protocol: Protocol::Life, value: 1 } => {
				debug_assert!(effect.command == 2);
				self.push_effect_input(effect, player);
			},
    		_ => () // card has no active effect e.g. Metal 2
		}
	}

	fn use_input(&mut self, action: u8) {
		if self.input_required() {
			if action >= self.num_input_options() {
				panic!("Invalid action");
			}
			let mut input = self.pop_input();
			match &input.origin {
				InputOrigin::GameRule(rule_action) => {
					match rule_action {
						RuleAction::Compile => {
							let stack_idx = self.compile_options().iter()
								.enumerate()
								.filter(|(_, p)| **p)
								.map(|(i, _)| i)
								.nth(action as usize).unwrap();
								// .filter_map(|(i, p)| if **p { Some(i) } else { None })
							self.compile(stack_idx.try_into().expect(""));
						},
						RuleAction::PlayCard => {
							match &input.stage {
								0 => {
									// choose card
									input.step(action);
									self.event_stack.push(QueuedEvent { event_type: Event::Input(input), player: self.turn_player });
								},
								1 => {
									// 0 is face-down, 1 is face-up
									input.step(action);
									self.event_stack.push(QueuedEvent { event_type: Event::Input(input), player: self.turn_player });
								},
								2 => {
									// stack to commit to
									let card_idx = input.state[0];
									let card = self.players[self.turn_player as usize].hand.take(card_idx);
									let is_facedown = input.state[1] == 0;
									let face = if is_facedown { CardFace::FaceDown(0) } else { CardFace::FaceUp };
									let played_card = PlayedCard { card, face };
									let stack_offset = self.stack_options_for_play(played_card, self.turn_player)[action as usize];
									let commit = (played_card, stack_offset);
									let event = QueuedEvent { event_type: Event::Commit(commit), player: self.turn_player };
									self.event_stack.push(event);
								},
								_ => unreachable!()
							}
						},
						RuleAction::Refresh => {
							match action {
								0 => self.change_phase(InputPhase::PlayCard, self.turn_player),
								1 => {
									self.change_phase(InputPhase::CheckCache, self.turn_player);
									self.refresh(self.turn_player);
								},
								_ => unreachable!()
							}
						},
						RuleAction::Discard => {
							self.clear_cache_discard(action, self.turn_player);
						},
						RuleAction::EffectOrder => {
							todo!();
						},
					}
				},
				InputOrigin::CardEffect(effect) => {
					todo!();
				}
			}
		}
	}
	fn resolve_until_input(&mut self) {
		// queue the base input action for the game phase
		while !self.input_required() && self.input_phase != InputPhase::GameOver {
			if let Some(front_event) = self.event_stack.pop() {
				match front_event.event_type {
					Event::Input(_) => unreachable!(),
					Event::Commit((card, stack_idx)) => {
						self.resolve_log.push_back(format!("Player {} committed {} to stack {}", front_event.player, card, stack_idx));
						self.commit(card, stack_idx, front_event.player);
					},
					Event::PlaceCard((card, stack_idx)) => {
						self.resolve_log.push_back(format!("Player {} placed {} in stack {}", front_event.player, card, stack_idx));
						self.place_card(card, stack_idx, front_event.player);
					},
					Event::PhaseChange(phase) => {
						self.resolve_log.push_back(format!("The phase changed to {} of Player {}'s turn", phase, front_event.player));
						self.change_phase(phase, front_event.player);
					},
					Event::Effect(effect) => {
						self.resolve_effect(effect, front_event.player);
					},
					Event::Trigger(trigger) => {
						let options = self.live_trigger_set(trigger, front_event.player);
				 		match options.len() {
							0 => (),
							1 => todo!(),
							_ => self.queue_input(InputOrigin::GameRule(RuleAction::EffectOrder), self.turn_player),
						}
					},
				}
			}
		}
	}
	pub fn act(&mut self, action: u8) {
		self.use_input(action);
		self.resolve_until_input();
	}

	fn card_on_board_value(&self, stack_idx: u8, card_idx: u8) -> u8 {
		let stack = self.stack_at(stack_idx);
		let played_card = stack.0[card_idx as usize];
		if played_card.face == CardFace::FaceUp {
			played_card.card.value
		} else {
			if let Some(&dark2_stack) = self.visible_c1s.get(&Card::new(Protocol::Darkness, 2)) {
				if stack_idx == dark2_stack {
					return 4;
				}
			}
			2
		}
	}
	fn stack_value(&self, stack_idx: u8) -> u8 {
		let mut sum = self.stack_at(stack_idx).0.iter().enumerate()
			.map(|(i, _)| self.card_on_board_value(stack_idx, i.try_into().expect("")))
			.sum::<u8>();
		if let Some(&metal0_stack) = self.visible_c1s.get(&Card { protocol: Protocol::Metal, value: 0 }) {
			if !metal0_stack != stack_idx {
				sum -= 2;
			}
		}
		sum.max(0)
	}
	/// Where the current player can compile
	fn compile_options(&self) -> [bool; 3] {
		let mut options = [false; 3];
		for (i, (p0_i, p1_i)) in (0..=2).zip(3..=5).enumerate() {
			let p0_val = self.stack_value(p0_i);
			let p1_val = self.stack_value(p1_i);
			let (this_val, other_val) = if self.turn_player == 0 {
				(p0_val, p1_val)
			} else {
				(p1_val, p0_val)
			};
			if this_val >= 10 && this_val > other_val {
				options[i] = true;
			}
		}
		options
	}
}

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
	// draft process
	// have a "display" option for choosing
}
