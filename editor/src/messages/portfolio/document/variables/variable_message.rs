use crate::messages::prelude::*;
use graph_craft::document::value::TaggedValue;
use variable_types::VariableId;

#[impl_message(Message, DocumentMessage, Variable)]
#[derive(PartialEq, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum VariableMessage {
	#[child]
	Palette(PaletteMessage),
	Set {
		id: VariableId,
		value: TaggedValue,
	},
	Clear {
		id: VariableId,
	},
}
