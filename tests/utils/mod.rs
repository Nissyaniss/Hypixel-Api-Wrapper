use hypixel_api_wrapper::skyblock::SkyblockPlayer;

use crate::utils::{forge::SkyblockForgeHelper, skill_tree::SkillTreeDataHelper};

pub mod forge;
pub mod skill_tree;

#[derive(Debug, Default)]
pub struct PlayerHelper(SkyblockPlayer);

impl PlayerHelper {
    pub fn with_forge(mut self, forge: SkyblockForgeHelper) -> Self {
        self.0.forge = Some(forge.0);

        self
    }

    pub fn with_skill_tree(mut self, skill_tree: SkillTreeDataHelper) -> Self {
        self.0.skill_tree = Some(skill_tree.0);

        self
    }

    pub fn build(&self) -> SkyblockPlayer {
        self.0.clone()
    }
}
