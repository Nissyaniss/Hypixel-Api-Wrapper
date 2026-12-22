use std::collections::HashMap;

use hypixel_api_wrapper::skyblock::{ForgeEntry, SkyblockForgeInfo};

#[derive(Debug, Default, Clone)]
pub struct SkyblockForgeHelper(pub(crate) SkyblockForgeInfo);

impl SkyblockForgeHelper {
    pub fn add_forge(mut self, forge: ForgeHelper, forge_name: &impl ToString) -> Self {
        self.0
            .forge_processes
            .insert(forge_name.to_string(), forge.0);

        self
    }
}

#[derive(Debug, Default, Clone)]
pub struct ForgeHelper(HashMap<String, ForgeEntry>);

impl ForgeHelper {
    pub fn add_entry(mut self, forge_entry: ForgeEntry, index: u8) -> Self {
        self.0.insert(index.to_string(), forge_entry);

        self
    }

    #[allow(dead_code)] // is used
    pub fn build(self) -> HashMap<String, ForgeEntry> {
        self.0
    }
}

#[derive(Debug, Default)]
pub struct ForgeEntryHelper(ForgeEntry);

impl ForgeEntryHelper {
    pub fn kind(mut self, kind: &impl ToString) -> Self {
        self.0.kind = kind.to_string();

        self
    }

    pub fn id(mut self, id: &impl ToString) -> Self {
        self.0.id = id.to_string();

        self
    }

    pub const fn start_time(mut self, start_time: i64) -> Self {
        self.0.start_time = start_time;

        self
    }

    pub const fn slot(mut self, slot: u8) -> Self {
        self.0.slot = slot;

        self
    }

    pub fn build(&self) -> ForgeEntry {
        self.0.clone()
    }
}
