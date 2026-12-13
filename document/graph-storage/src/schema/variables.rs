use std::collections::HashMap;

use crate::{Attributes, PaletteId, TimeStamp, Value, VariableId};
use serde::{Deserialize, Serialize};

/// A single variable with LWW consistency
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VariableEntry {
	/// Timestamp of last write to the value for tiebreaking
	pub presence: TimeStamp,
	pub value: Value,
	pub attributes: Attributes,
}

/// A single variable palette
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VariablePaletteEntry {
	pub attributes: Attributes,
}

pub type VariableStore = HashMap<VariableId, VariableEntry>;
pub type VariablePaletteStore = HashMap<PaletteId, VariablePaletteEntry>;
