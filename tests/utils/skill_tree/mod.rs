use std::collections::HashMap;

use hypixel_api_wrapper::skyblock::SkyblockSkillTreeData;
use serde_json::{Value, json};

#[derive(Debug, Default)]
pub struct SkillTreeDataHelper(pub(crate) SkyblockSkillTreeData);

impl SkillTreeDataHelper {
    pub fn add_node(mut self, node: SkillNodeHelper) -> Self {
        self.0.nodes.insert(node.0, node.1);

        self
    }

    pub fn add_selected_skill_tree_slot(mut self, name: impl ToString, selected_slot: u8) -> Self {
        let mut selected_skill_tree_slot = HashMap::new();
        selected_skill_tree_slot.insert(name.to_string(), selected_slot);
        self.0.selected_skill_tree_slot = Some(selected_skill_tree_slot);

        self
    }
}

#[derive(Debug, Default, Clone)]
pub struct SkillNodeHelper(String, pub(crate) HashMap<String, Value>);

impl SkillNodeHelper {
    pub fn node_name(mut self, name: &impl ToString) -> Self {
        self.0 = name.to_string();

        self
    }

    pub fn add_skill(mut self, skill_name: impl ToString, level: u8) -> Self {
        self.1.insert(skill_name.to_string(), json!(level));

        self
    }
}
