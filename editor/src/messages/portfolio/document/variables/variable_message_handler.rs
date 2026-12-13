use crate::messages::portfolio::document::utility_types::network_interface::{InputConnector, NodeNetworkInterface};
use crate::messages::prelude::*;
use graph_craft::document::value::TaggedValue;
use graph_craft::document::{NetworkLocation, NodeInput};
use variable_types::VariableId;

#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct VariableValues {
	#[serde(
		serialize_with = "graphene_std::vector::vector_types::vector::serialize_hashmap",
		deserialize_with = "graphene_std::vector::vector_types::vector::deserialize_hashmap"
	)]
	// #[serde(serialize_with = "serialize_sorted")]
	contents: HashMap<VariableId, TaggedValue>,
}

impl VariableValues {
	pub fn get(&self, variable_id: VariableId) -> Option<TaggedValue> {
		self.contents.get(&variable_id).cloned()
	}
}

#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize, ExtractField)]
pub struct VariableMessageHandler {
	#[serde(skip)]
	pub palette_message_handler: PaletteMessageHandler,
	pub values: VariableValues,
}

#[derive(ExtractField)]
pub struct VariableMessageContext<'a> {
	pub network_interface: &'a mut NodeNetworkInterface,
	pub palette_open: bool,
}

/// Iterate through all inputs in the graph and all nested definitions including inputs form nodes and direct exports from nodes
fn all_inputs(network_interface: &NodeNetworkInterface) -> impl Iterator<Item = (NetworkLocation, InputConnector, &NodeInput)> {
	let root = network_interface.document_network();
	let locations = root.definitions.keys().copied().map(Some).chain([None]);
	let networks = locations.filter_map(|location| root.located_network(location).map(|network| (location, network)));
	let node_inputs = networks.clone().flat_map(|(location, network)| {
		network.nodes.iter().flat_map(move |(&node_id, node)| {
			let with_connectors = node.inputs.iter().enumerate().map(move |(index, input)| (InputConnector::node_at_index(node_id, index), input));
			with_connectors.map(move |(connector, input)| (location, connector, input))
		})
	});

	let network_exports = networks.flat_map(|(location, network)| network.exports.iter().enumerate().map(move |(index, input)| (location, InputConnector::Export(index), input)));

	network_exports.chain(node_inputs)
}

/// Find only inputs referencing a variable
fn inputs_referencing_variable(network_interface: &NodeNetworkInterface, variable_id: VariableId) -> impl Iterator<Item = (NetworkLocation, InputConnector)> {
	all_inputs(network_interface)
		.filter(move |(_, _, input)| input.as_value() == Some(&TaggedValue::Variable(variable_id)))
		.map(|(location, connector, _)| (location, connector))
}

#[message_handler_data]
impl MessageHandler<VariableMessage, VariableMessageContext<'_>> for VariableMessageHandler {
	fn process_message(&mut self, message: VariableMessage, responses: &mut VecDeque<Message>, context: VariableMessageContext) {
		let VariableMessageContext { network_interface, palette_open } = context;
		match message {
			VariableMessage::Palette(message) => self.palette_message_handler.process_message(message, responses, PaletteMessageContext { palette_open }),
			VariableMessage::Set { id, value } => {
				self.values.contents.insert(id, value);
				responses.add(InspectorMessage::Refresh);
				responses.add(NodeGraphMessage::RunDocumentGraph);
			}
			VariableMessage::Clear { id } => {
				if let Some(value) = self.values.contents.remove(&id) {
					assert!(value != TaggedValue::Variable(id), "no recursive variable definitions");
					let inputs: Vec<_> = inputs_referencing_variable(network_interface, id).collect();
					for (location, input_connector) in inputs {
						network_interface.set_input_slot_at(&input_connector, location, NodeInput::value(value.clone(), false));
					}
					responses.add(InspectorMessage::Refresh);
					responses.add(NodeGraphMessage::RunDocumentGraph);
				}
			}
		}
		debug_assert!(!self.invalid_references(network_interface));
	}

	fn actions(&self) -> ActionList {
		actions!(VariableMessageDiscriminant;)
	}
}

impl VariableMessageHandler {
	pub fn is_empty(&self) -> bool {
		self.values.contents.is_empty()
	}

	/// Unordered graph updates may mean that variables are used before being defined or cleared before all references are removed.
	pub fn invalid_references(&self, network_interface: &NodeNetworkInterface) -> bool {
		let is_unreferenced_variable = |input: &NodeInput| {
			let Some(&TaggedValue::Variable(id)) = input.as_value() else { return false };
			!self.values.contents.contains_key(&id)
		};
		all_inputs(network_interface).filter(|(_, _, input)| is_unreferenced_variable(input)).next().is_some()
	}
}

#[cfg(test)]
mod variable_tests {
	use super::*;
	use crate::messages::portfolio::document::node_graph::document_node_definitions;
	use crate::messages::portfolio::document::utility_types::network_interface::{InputConnector, OutputConnector};
	use crate::node_graph_executor::{Observation, ObservedConnector};
	use crate::test_utils::test_prelude::*;
	use core_types::ContextOverrides;
	use core_types::list::Item;
	use core_types::uuid::NodeId;
	use graph_craft::document::NodeInput;

	const VARIABLE_ID: VariableId = VariableId::new(42);

	fn observe_color_output(editor: &mut EditorTestUtils, node_path: Vec<NodeId>) -> Color {
		let connector = ObservedConnector::Output;
		let overrides = ContextOverrides::default();
		let observed = editor.runtime.observe(Observation { node_path, connector, overrides });
		*observed.expect("read output of value node").downcast::<Item<Color>>().expect("downcast as color").element()
	}

	async fn color_value_from_variable(editor: &mut EditorTestUtils, variable_id: VariableId) -> NodeId {
		let node_id = NodeId::new();
		let value_definition = document_node_definitions::resolve_proto_node_type(graphene_std::math_nodes::color_value::IDENTIFIER).expect("create color value");
		let node_template = Box::new(value_definition.node_template_input_override([None, Some(NodeInput::value(TaggedValue::Variable(variable_id), false))]));
		editor.handle_message(NodeGraphMessage::InsertNode { node_id, node_template }).await;

		let input_connector = InputConnector::Export(0);
		let output_connector = OutputConnector::node(node_id, 0);
		editor.handle_message(NodeGraphMessage::CreateWire { output_connector, input_connector }).await;
		node_id
	}

	#[tokio::test]
	async fn reads_latest_set() {
		let mut editor = EditorTestUtils::create();
		editor.new_document().await;

		let value = TaggedValue::Color(Color::RED);
		editor.handle_message(VariableMessage::Set { id: VARIABLE_ID, value }).await;

		let node_id = color_value_from_variable(&mut editor, VARIABLE_ID).await;
		assert!(observe_color_output(&mut editor, vec![node_id]) == Color::RED);

		let value = TaggedValue::Color(Color::BLUE);
		editor.handle_message(VariableMessage::Set { id: VARIABLE_ID, value }).await;
		assert!(observe_color_output(&mut editor, vec![node_id]) == Color::BLUE);
	}

	#[tokio::test]
	async fn clear_preserves_last_value() {
		let mut editor = EditorTestUtils::create();
		editor.new_document().await;

		let value = TaggedValue::Color(Color::RED);
		editor.handle_message(VariableMessage::Set { id: VARIABLE_ID, value }).await;

		let node_id = color_value_from_variable(&mut editor, VARIABLE_ID).await;
		assert!(observe_color_output(&mut editor, vec![node_id]) == Color::RED);

		editor.handle_message(VariableMessage::Clear { id: VARIABLE_ID }).await;
		assert!(observe_color_output(&mut editor, vec![node_id]) == Color::RED);
	}
}
