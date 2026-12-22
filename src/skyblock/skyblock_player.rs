use std::collections::HashMap;

use jiff::{SignedDuration, Timestamp};
use serde::Deserialize;
use serde_json::Value;

use crate::error::Error;

/// Data result from <https://api.hypixel.net/v2/skyblock/profiles>
#[derive(Debug, Deserialize)]
pub struct SkyblockProfilesData {
    pub profiles: Vec<SkyblockProfile>,

    /// Symbolizes data that i don't find useful to be named
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// A Skyblock Profile
#[derive(Debug, Deserialize, Clone)]
pub struct SkyblockProfile {
    /// A [`HashMap`] of the members of a profile, "uuid" => [`SkyblockPlayer`]
    pub members: HashMap<String, SkyblockPlayer>,
    /// "cute name" of the profile, for example: Lemon \
    /// If used for getting a specific profile the name must be capitalized
    /// # Example
    ///
    /// ```text
    /// if player.cute_name == "lemon".to_string() {} // will never be true
    /// if player.cute_name == "Lemon".to_string() {} // will be true if cute_name == "Lemon"
    /// ```
    pub cute_name: String,

    /// Symbolizes data that i don't find useful to be named
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// A Skyblock player
#[derive(Debug, Deserialize, Clone, Default, PartialEq, Eq)]
pub struct SkyblockPlayer {
    /// [`SkyblockForgeInfo`] of the player
    pub forge: Option<SkyblockForgeInfo>,

    /// [`SkyblockSkillTreeData`] of the player
    pub skill_tree: Option<SkyblockSkillTreeData>,

    /// Symbolizes data that i don't find useful to be named
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Information about a forge status of a player
#[derive(Debug, Deserialize, Clone, Default, PartialEq, Eq)]
pub struct SkyblockForgeInfo {
    /// All active forge processes of the player, refer to [`SkyblockForgeProcesses`]
    pub forge_processes: SkyblockForgeProcesses,

    /// Symbolizes data that i don't find useful to be named
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Symbolize a forge active processes \
/// Its a `HashMap<String, HashMap<String, ForgeEntry>>` because the api data is made like this :
/// ```json
/// "forge_1": {
///     "1": {
///         <ForgeEntry>
///     }   
/// }
/// ```
///
/// I don't know why but i prefer to handle it if a `forge_2` were to exist or a `forge_2` already exists \
/// For the time being `[SkyblockPlayer::get_forge_processes]` get exclusively from `forge_1` \
/// If I come in contact with the problem I will fix it.
///
/// For example, to get to the process 1 of a player in possession of a `forge_1`:
/// ```text
/// skyblock_forge_processes.get("forge_1").unwrap().get("1").unwrap();
/// ```
pub type SkyblockForgeProcesses = HashMap<String, HashMap<String, ForgeEntry>>;

/// Data of all the skill trees of a player
#[derive(Debug, Deserialize, Clone, Default, PartialEq, Eq)]
pub struct SkyblockSkillTreeData {
    /// Different nodes of the skill trees:
    /// - `mining`
    /// - `foraging`
    /// - `mining_<2-5>` for the loadout slots
    /// - `foraging_<2-5>` for the loadout slots
    pub nodes: HashMap<String, HashMap<String, Value>>,

    /// Information about which skill tree is selected in the loadouts. \
    /// If skill loadouts where never used it will not have any value. \
    /// `"skill name"` => [`u8`]
    pub selected_skill_tree_slot: Option<HashMap<String, u8>>,

    /// Symbolizes data that i don't find useful to be named
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// A forge entry
#[derive(Debug, Deserialize, Clone, PartialEq, Eq, Default)]
pub struct ForgeEntry {
    /// Type of the forge craft, i.e `REFINING`
    #[serde(rename = "type")]
    pub kind: String,

    /// Id of the forge item, i.e `REFINED_MITHRIL`
    pub id: String,

    /// Start time of the item from epoch as milliseconds
    #[serde(rename = "startTime")]
    pub start_time: i64,

    /// Slot of the item
    pub slot: u8,
}

impl SkyblockPlayer {
    /// Get all forge processes as a [`HashMap`], i.e "1" => [`ForgeEntry`]
    ///
    /// # Errors
    ///
    /// Return `Err` if [`SkyblockPlayer::forge`] is `None`
    pub fn get_forge_processes(&self) -> Result<Option<HashMap<String, ForgeEntry>>, Error> {
        let Some(forge_info) = self.forge.clone() else {
            return Err(Error::FieldMissing("forge".to_string()));
        };

        Ok(forge_info.forge_processes.get("forge_1").cloned())
    }

    /// Get the mining skill tree as a [`HashMap`], i.e `"quick_forge"` => [`Value`]
    ///
    /// # Errors
    ///
    /// Return `Err` if [`SkyblockPlayer::skill_tree`] is `None`
    pub fn get_selected_mining_skill_tree(&self) -> Result<HashMap<String, Value>, Error> {
        let Some(skill_trees) = self.skill_tree.clone() else {
            return Err(Error::FieldMissing("skill_tree".to_string()));
        };

        let selected_skill_tree = skill_trees
            .selected_skill_tree_slot
            .map_or(1, |selected_skill_tree_slot| {
                selected_skill_tree_slot.get("mining").copied().unwrap_or(1)
            });

        let node_name = if selected_skill_tree == 1 {
            "mining".to_string()
        } else {
            format!("mining_{selected_skill_tree}")
        };

        let Some(mining_node) = skill_trees.nodes.get(&node_name).cloned() else {
            return Err(Error::FieldMissing(node_name));
        };

        Ok(mining_node)
    }

    /// Checks if a [`ForgeEntry`] at the given index is finished from `now`
    ///
    /// # Errors
    ///
    /// Return `Err` if :
    /// - fails to construct a [`Timestamp`] from `forge_entry.start_time`
    /// - fails to add the result from [`Self::get_forge_time`] with `time_to_forge`
    /// - [`Self::get_forge_time`] fails
    pub fn is_forge_entry_finished(
        &self,
        index: u8,
        time_to_forge: SignedDuration,
        now: Timestamp,
    ) -> Result<bool, Error> {
        let Some(entry) = self.get_forge_entry(index)? else {
            return Err(Error::FieldMissing(index.to_string()));
        };
        let start = Timestamp::from_millisecond(entry.start_time)?;
        let timestamp = start.checked_add(self.get_forge_time(time_to_forge)?)?;

        Ok(now >= timestamp)
    }

    /// Calculate the time for a forge craft, taking into account the quick forge perk
    ///
    /// # Errors
    ///
    /// Return `Err` if [`Self::get_selected_mining_skill_tree`] fails
    pub fn get_forge_time(&self, time: SignedDuration) -> Result<SignedDuration, Error> {
        let mining_tree = self.get_selected_mining_skill_tree()?;

        let quick_forge_level = mining_tree
            .get("quick_forge")
            .map_or(0.0, |value| value.as_f64().unwrap_or(0.0));

        let time_reduction_multiplier = if quick_forge_level == 0.0 {
            1.0
        } else {
            // (10.0 + quick_forge_level * 0.5 + (quick_forge_level * 0.05).floor() * 10.0).min(30)
            let calc = f64::mul_add(
                (quick_forge_level * 0.05).floor(),
                10.0,
                f64::mul_add(quick_forge_level, 0.5, 10.0),
            )
            .min(30.0);
            1.0 - (calc / 100.0)
        };

        Ok(time.mul_f64(time_reduction_multiplier))
    }

    /// Get the [`ForgeEntry`] at a given index. Will return Ok(None) if entry is missing from the processes
    ///
    /// # Errors
    ///
    /// Return `Err` if [`Self::get_forge_processes`] fails or if [`Self::get_forge_processes`] returns Ok(None)
    pub fn get_forge_entry(&self, index: u8) -> Result<Option<ForgeEntry>, Error> {
        let Some(forge_processes) = self.get_forge_processes()? else {
            return Err(Error::FieldMissing("forge_1".to_string()));
        };

        let Some(entry) = forge_processes.get(&index.to_string()).cloned() else {
            return Ok(None);
        };

        Ok(Some(entry))
    }
}
