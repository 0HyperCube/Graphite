#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Ord, Eq, Hash, graphene_hash::CacheHash, dyn_any::DynAny)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PaletteId(u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Ord, Eq, Hash, graphene_hash::CacheHash, dyn_any::DynAny)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SampleId(u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Ord, Eq, Hash, graphene_hash::CacheHash, dyn_any::DynAny)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct VariableId {
	pub palette: PaletteId,
	pub sample: SampleId,
}

impl VariableId {
	pub const fn new(value: u64) -> Self {
		Self {
			palette: PaletteId((value >> 32) as u32),
			sample: SampleId(value as u32),
		}
	}
}

impl From<u64> for VariableId {
	fn from(value: u64) -> Self {
		Self::new(value)
	}
}

impl From<VariableId> for u64 {
	fn from(value: VariableId) -> Self {
		((value.palette.0 as u64) << 32) | (value.sample.0 as u64)
	}
}

impl From<PaletteId> for u64 {
	fn from(value: PaletteId) -> Self {
		(value.0 as u64) << 32
	}
}

impl std::fmt::Display for VariableId {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let numeric: u64 = (*self).into();
		write!(f, "{}", numeric)
	}
}

impl std::fmt::Display for PaletteId {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.0)
	}
}

#[cfg(test)]
mod test {
	use super::*;
	#[test]
	fn variable_id_roundtrip() {
		for palette in (0..10).map(PaletteId) {
			for sample in (0..10).map(SampleId) {
				let start = VariableId { palette, sample };
				let intermediate: u64 = start.into();
				assert_eq!(start, intermediate.into())
			}
		}
	}
}
