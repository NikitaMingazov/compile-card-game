use std::fmt::Display;
use super::card::Card;

#[derive(Debug)]
#[derive(Copy, Clone, Hash, PartialEq, Eq)]
pub enum Protocol {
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
	pub(super) fn cards_for(protocol: Protocol) -> Vec<Card> {
		let values: [u8; 6] = match protocol {
			Protocol::Ice | Protocol::Peace | Protocol::Love => [1, 2, 3, 4, 5, 6],
			Protocol::Diversity => [0, 1, 3, 4, 5, 6],
			Protocol::Gravity | Protocol::Assimilation => [0, 1, 2, 4, 5, 6],
			Protocol::Metal | Protocol::Corruption | Protocol::Courage => [0, 1, 2, 3, 5, 6],
			_ => [0, 1, 2, 3, 4, 5],
		};
		values.iter()
			.map(|&value| Card::new(protocol, value))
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
