#[cfg(test)]
mod get_forge_processes {
    use crate::utils::{
        PlayerHelper,
        forge::{ForgeEntryHelper, ForgeHelper, SkyblockForgeHelper},
    };

    #[test]
    fn good_data() {
        let forge_1 = ForgeHelper::default().add_entry(
            ForgeEntryHelper::default()
                .kind(&"REFINING")
                .id(&"REFINED_MITHRIL")
                .start_time(1_766_300_000_000)
                .slot(1)
                .build(),
            1,
        );
        let forge = SkyblockForgeHelper::default().add_forge(forge_1.clone(), &"forge_1");
        let player = PlayerHelper::default().with_forge(forge).build();

        let actual = player.get_forge_processes().unwrap();
        let expected = Some(forge_1.build());

        assert_eq!(actual, expected);
    }

    #[test]
    #[should_panic = "FieldMissing(\"forge\")"]
    fn no_forge() {
        let player = PlayerHelper::default().build();

        player.get_forge_processes().unwrap();
    }

    #[test]
    fn no_forge_1() {
        let forge = SkyblockForgeHelper::default();
        let player = PlayerHelper::default().with_forge(forge).build();
        let actual = player.get_forge_processes().unwrap();

        assert_eq!(actual, None);
    }
}

mod get_selected_mining_skill_tree {
    use crate::utils::{
        PlayerHelper,
        skill_tree::{SkillNodeHelper, SkillTreeDataHelper},
    };

    #[test]
    fn good_data() {
        let mining_node = SkillNodeHelper::default()
            .node_name(&"mining")
            .add_skill("skill", 20);
        let skill_tree = SkillTreeDataHelper::default()
            .add_node(mining_node.clone())
            .add_selected_skill_tree_slot("mining", 1);
        let player = PlayerHelper::default().with_skill_tree(skill_tree).build();

        let actual = player.get_selected_mining_skill_tree().unwrap();
        let expected = mining_node.1;

        assert_eq!(actual, expected);
    }

    #[test]
    fn good_data_different_slot() {
        let mining_node = SkillNodeHelper::default()
            .node_name(&"mining_3")
            .add_skill("skill", 20);
        let skill_tree = SkillTreeDataHelper::default()
            .add_node(mining_node.clone())
            .add_selected_skill_tree_slot("mining", 3);
        let player = PlayerHelper::default().with_skill_tree(skill_tree).build();

        let actual = player.get_selected_mining_skill_tree().unwrap();
        let expected = mining_node.1;

        assert_eq!(actual, expected);
    }

    #[test]
    #[should_panic = "FieldMissing(\"mining_3\")"]
    fn missing_different_slot() {
        let skill_tree = SkillTreeDataHelper::default().add_selected_skill_tree_slot("mining", 3);
        let player = PlayerHelper::default().with_skill_tree(skill_tree).build();

        player.get_selected_mining_skill_tree().unwrap();
    }

    #[test]
    #[should_panic = "FieldMissing(\"mining\")"]
    fn missing() {
        let skill_tree = SkillTreeDataHelper::default().add_selected_skill_tree_slot("mining", 1);
        let player = PlayerHelper::default().with_skill_tree(skill_tree).build();

        player.get_selected_mining_skill_tree().unwrap();
    }

    #[test]
    #[should_panic = "FieldMissing(\"skill_tree\")"]
    fn no_skill_tree() {
        let player = PlayerHelper::default().build();

        player.get_selected_mining_skill_tree().unwrap();
    }
}

mod is_forge_entry_finished {
    use jiff::{SignedDuration, Timestamp};

    use crate::utils::{
        PlayerHelper,
        forge::{ForgeEntryHelper, ForgeHelper, SkyblockForgeHelper},
        skill_tree::{SkillNodeHelper, SkillTreeDataHelper},
    };

    #[test]
    fn good_data() {
        let forge_1 = ForgeHelper::default().add_entry(
            ForgeEntryHelper::default()
                .kind(&"REFINING")
                .id(&"REFINED_MITHRIL")
                .start_time(1_766_300_000_000)
                .slot(1)
                .build(),
            1,
        );
        let mining_node = SkillNodeHelper::default()
            .node_name(&"mining")
            .add_skill("skill", 20);
        let skill_tree = SkillTreeDataHelper::default()
            .add_node(mining_node)
            .add_selected_skill_tree_slot("mining", 1);
        let forge = SkyblockForgeHelper::default().add_forge(forge_1, &"forge_1");
        let player = PlayerHelper::default()
            .with_forge(forge)
            .with_skill_tree(skill_tree)
            .build();

        let actual = player
            .is_forge_entry_finished(1, SignedDuration::ZERO, Timestamp::now())
            .unwrap();

        assert!(actual);
    }

    #[test]
    #[should_panic = "FieldMissing(\"2\")"]
    fn index_missing() {
        let forge_1 = ForgeHelper::default();
        let forge = SkyblockForgeHelper::default().add_forge(forge_1, &"forge_1");
        let player = PlayerHelper::default().with_forge(forge).build();

        player
            .is_forge_entry_finished(2, SignedDuration::ZERO, Timestamp::now())
            .unwrap();
    }
}

mod get_forge_entry {
    use crate::utils::{PlayerHelper, forge::SkyblockForgeHelper};

    #[test]
    #[should_panic = "FieldMissing(\"forge_1\")"]
    fn no_forge_1() {
        let forge = SkyblockForgeHelper::default();
        let player = PlayerHelper::default().with_forge(forge).build();

        player.get_forge_entry(1).unwrap();
    }
}

mod get_forge_time {
    use jiff::SignedDuration;

    use crate::utils::{
        PlayerHelper,
        skill_tree::{SkillNodeHelper, SkillTreeDataHelper},
    };

    fn helper_fun(quick_forge_level: u8, correct_quick_forge_reduction: f64) -> bool {
        let mining_node = SkillNodeHelper::default()
            .node_name(&"mining")
            .add_skill("quick_forge", quick_forge_level);
        let skill_tree = SkillTreeDataHelper::default()
            .add_node(mining_node)
            .add_selected_skill_tree_slot("mining", 1);
        let player = PlayerHelper::default().with_skill_tree(skill_tree).build();

        let actual = player
            .get_forge_time(SignedDuration::from_secs(100))
            .unwrap();
        let expected =
            SignedDuration::from_secs_f64(100.0f64.mul_add(-correct_quick_forge_reduction, 100.0));

        actual == expected
    }

    #[test]
    fn test_level_1() {
        assert!(helper_fun(1, 0.105));
    }

    #[test]
    fn test_level_5() {
        assert!(helper_fun(5, 0.125));
    }

    #[test]
    fn test_level_10() {
        assert!(helper_fun(10, 0.15));
    }

    #[test]
    fn test_level_15() {
        assert!(helper_fun(15, 0.175));
    }

    #[test]
    fn test_level_19() {
        assert!(helper_fun(19, 0.195));
    }

    #[test]
    fn test_level_20() {
        assert!(helper_fun(20, 0.3));
    }
}
