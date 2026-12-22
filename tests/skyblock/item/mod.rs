mod from_file {
    use hypixel_api_wrapper::skyblock::{ForgeItem, ForgeRecipe, Item};
    use serde_json::json;

    #[test]
    fn good_data() {
        let actual = ForgeItem::from_file("./tests/assets/REFINED_MITHRIL.json").unwrap();
        let expected = ForgeItem {
            internal_name: "REFINED_MITHRIL".to_string(),
            recipes: vec![ForgeRecipe {
                duration: 21600,
                extra: json!({
                	"type": "forge",
      				"inputs": [
        				"ENCHANTED_MITHRIL:160"
      				],
      				"count": 1,
      				"overrideOutputId": "REFINED_MITHRIL"}),
            }],
            extra: json!({
                "itemid": "minecraft:paper",
                "displayname": "§5Refined Mithril",
                "nbttag": "{ExtraAttributes:{id:\"REFINED_MITHRIL\"},HideFlags:254,ItemModel:\"hypixel_skyblock:item/uncategorized/refined_mithril\",display:{Lore:[0:\"§8Collection Item\",1:\"\",2:\"§5§lEPIC DWARVEN METAL\"],Name:\"§5Refined Mithril\"}}",
                "damage": 0,
                "lore": [
                  "§8Collection Item",
                  "",
                  "§5§lEPIC DWARVEN METAL"
                ],
                "clickcommand": "viewrecipe",
                "crafttext": "Requires: HotM 2",
                "modver": "Firmament 44.2.0-dev+mc26.1.2+g00fd3323",
                "infoType": "WIKI_URL",
                "info": [
                  "https://hypixelskyblock.minecraft.wiki/w/Refined_Mithril"
                ],
            }),
        };

        assert_eq!(actual, expected);
    }
}

mod from_string {
    use hypixel_api_wrapper::skyblock::{ForgeItem, ForgeRecipe, Item};
    use serde_json::json;

    #[test]
    fn good_data() {
        let actual =
            ForgeItem::from_string(include_str!("../../.././tests/assets/REFINED_MITHRIL.json"))
                .unwrap();
        let expected = ForgeItem {
            internal_name: "REFINED_MITHRIL".to_string(),
            recipes: vec![ForgeRecipe {
                duration: 21600,
                extra: json!({
                	"type": "forge",
      				"inputs": [
        				"ENCHANTED_MITHRIL:160"
      				],
      				"count": 1,
      				"overrideOutputId": "REFINED_MITHRIL"}),
            }],
            extra: json!({
                "itemid": "minecraft:paper",
                "displayname": "§5Refined Mithril",
                "nbttag": "{ExtraAttributes:{id:\"REFINED_MITHRIL\"},HideFlags:254,ItemModel:\"hypixel_skyblock:item/uncategorized/refined_mithril\",display:{Lore:[0:\"§8Collection Item\",1:\"\",2:\"§5§lEPIC DWARVEN METAL\"],Name:\"§5Refined Mithril\"}}",
                "damage": 0,
                "lore": [
                  "§8Collection Item",
                  "",
                  "§5§lEPIC DWARVEN METAL"
                ],
                "clickcommand": "viewrecipe",
                "crafttext": "Requires: HotM 2",
                "modver": "Firmament 44.2.0-dev+mc26.1.2+g00fd3323",
                "infoType": "WIKI_URL",
                "info": [
                  "https://hypixelskyblock.minecraft.wiki/w/Refined_Mithril"
                ],
            }),
        };

        assert_eq!(actual, expected);
    }
}
