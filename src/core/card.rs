/// Library-internal type representing a game card

use std::fmt::Display;
use super::Protocol;

#[derive(Debug)]
#[derive(Copy, Clone, Hash, PartialEq, Eq)]
pub(super) struct Card {
	pub(super) protocol: Protocol,
	pub(super) value: u8,
}

impl Card {
	pub(super) fn new(protocol: Protocol, value: u8) -> Self {
		Self { protocol, value }
	}
	pub(super) fn c1_is_start_trigger(&self) -> bool {
		match self.protocol {
			Protocol::Death => return self.value == 1,
			Protocol::Clarity => return self.value == 1,
			Protocol::Corruption => return self.value == 0,
			Protocol::Courage => return self.value == 0,
			Protocol::Unity => return self.value == 1,
			_ => return false,
		}
	}
	pub(super) fn c1_is_end_trigger(&self) -> bool {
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
	pub(super) fn c3_is_start_trigger(&self) -> bool {
		match self.protocol {
			Protocol::Psychic => return self.value == 1,
			Protocol::Spirit => return self.value == 1,
			Protocol::Chaos => return self.value == 3,
			_ => return false,
		}
	}
	pub(super) fn c3_is_end_trigger(&self) -> bool {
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
