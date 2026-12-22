use serde::Deserialize;
use std::collections::BTreeMap;

/// Created with https://github.com/Thomblin/xml_schema_generator then hand edited from parse error output.

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BattleRecord {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "playerRecords")]
    pub player_records: PlayerRecords,
    #[serde(rename = "matchDatas")]
    pub match_datas: MatchDatas,
    #[serde(rename = "reinforceItems")]
    pub reinforce_items: ReinforceItems,
    #[serde(rename = "Version")]
    pub version: String,
    #[serde(rename = "Seat")]
    pub seat: String,
    #[serde(rename = "BattleInfo")]
    pub battle_info: BattleInfo,
    #[serde(rename = "CreateTime")]
    pub create_time: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PlayerRecords {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "PlayerRecord", default)]
    pub player_record: Vec<PlayerRecord>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PlayerRecord {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub id: String,
    pub name: String,
    pub seed: String,
    pub ad: String,
    pub data: Data,
    #[serde(rename = "playerRoundRecords")]
    pub player_round_records: PlayerRoundRecords,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Data {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "reactorCore")]
    pub reactor_core: String,
    #[serde(rename = "MaxReactorCore")]
    pub max_reactor_core: String,
    #[serde(rename = "maxRoundSupply")]
    pub max_round_supply: String,
    #[serde(rename = "firstRoundSupply")]
    pub first_round_supply: String,
    #[serde(rename = "roundSupplyIncreaseValue")]
    pub round_supply_increase_value: String,
    pub team: String,
    #[serde(rename = "isLeader")]
    pub is_leader: String,
    #[serde(rename = "type")]
    pub data_type: String,
    #[serde(rename = "unitDatas")]
    pub unit_datas: DataUnitDatas,
    pub style: Style,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct DataUnitDatas {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "unitData", default)]
    pub unit_data: Vec<UnitDatasUnitData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UnitDatasUnitData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub id: String,
    #[serde(default)]
    pub techs: Vec<UnitDatasUnitDataTechs>,
    #[serde(rename = "unlockedTechs")]
    pub unlocked_techs: UnitDatasUnitDataUnlockedTechs,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UnitDatasUnitDataTechs {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(default)]
    pub tech: Vec<UnitDatasUnitDataTechsTech>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UnitDatasUnitDataTechsTech {
    pub data: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UnitDatasUnitDataUnlockedTechs {}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Style {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "unitStyles")]
    pub unit_styles: UnitStyles,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UnitStyles {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "unitStyle", default)]
    pub unit_style: Vec<UnitStyle>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UnitStyle {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "unitID")]
    pub unit_id: String,
    #[serde(rename = "allLevelSkinID")]
    pub all_level_skin_id: String,
    #[serde(rename = "skinStyles")]
    pub skin_styles: SkinStyles,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SkinStyles {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "skinStyle", default)]
    pub skin_style: Vec<SkinStyle>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SkinStyle {
    pub data: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PlayerRoundRecords {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "PlayerRoundRecord", default)]
    pub player_round_record: Vec<PlayerRoundRecord>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PlayerRoundRecord {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub round: String,
    #[serde(rename = "playerData")]
    pub player_data: PlayerData,
    #[serde(rename = "actionRecords")]
    pub action_records: ActionRecords,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PlayerData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "reactorCore")]
    pub reactor_core: String,
    pub supply: String,
    /// The previous fight's result. Since version 2340 it always reads "Win"; use
    /// `PlayerRecord::fight_results` there (see `FIGHT_RESULTS_LISTED_FROM`).
    #[serde(rename = "preRoundFightResult")]
    pub pre_round_fight_result: String,
    /// This player's fight results (version 2340 on). Up to 2386 every record lists every
    /// fight, the last included; from `LAST_FIGHT_UNLISTED_FROM` only the fights before this
    /// record's round.
    #[serde(rename = "roundFightResult")]
    pub round_fight_result: RoundFightResult,
    pub units: Units,
    #[serde(rename = "unitIndex")]
    pub unit_index: String,
    pub officers: Officers,
    #[serde(rename = "commanderSkills")]
    pub commander_skills: PlayerDataCommanderSkills,
    #[serde(rename = "activeTechnologies")]
    pub active_technologies: ActiveTechnologies,
    pub equipments: Equipments,
    /// The player's items by slot. From `EQUIPMENT_SLOTS_FROM` units name their items by slot.
    #[serde(rename = "equipmentDatas")]
    pub equipment_datas: EquipmentDatas,
    pub shop: Shop,
    pub contraptions: PlayerDataContraptions,
    #[serde(rename = "contraptionIndex")]
    pub contraption_index: String,
    pub bluepints: Bluepints,
    #[serde(rename = "energyTowerSkills")]
    pub energy_tower_skills: EnergyTowerSkills,
    #[serde(rename = "towerStrengthenLevels")]
    pub tower_strengthen_levels: TowerStrengthenLevels,
    #[serde(rename = "IsSpecialSupply")]
    pub is_special_supply: String,
    /// Buildings the player has put up (walls, cannons, barricades).
    #[serde(rename = "constructionSnapshotDatas")]
    pub construction_snapshot_datas: ConstructionSnapshotDatas,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct ConstructionSnapshotDatas {
    #[serde(rename = "ConstructionSnapshotData", default)]
    pub construction_snapshot_data: Vec<ConstructionSnapshotData>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct ConstructionSnapshotData {
    #[serde(rename = "Index")]
    pub index: String,
    /// A `ConstructionData` ID.
    #[serde(rename = "ID")]
    pub id: String,
    #[serde(rename = "Position")]
    pub position: PlayerDataUnitsNewUnitDataPosition,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Units {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "NewUnitData", default)]
    pub new_unit_data: Vec<UnitsNewUnitData>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct UnitsNewUnitData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub id: String,
    #[serde(rename = "Index")]
    pub index: String,
    #[serde(rename = "RoundCount")]
    pub round_count: String,
    #[serde(rename = "Durability")]
    pub durability: String,
    #[serde(rename = "Exp")]
    pub exp: String,
    #[serde(rename = "Level")]
    pub level: String,
    #[serde(rename = "Position")]
    pub position: PlayerDataUnitsNewUnitDataPosition,
    #[serde(rename = "EquipmentID")]
    pub equipment_id: String,
    /// Newer replays: one entry per equipped item.
    pub equipments: UnitEquipments,
    #[serde(rename = "IsRotate")]
    pub is_rotate: String,
    #[serde(rename = "SellSupply")]
    pub sell_supply: String,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct PlayerDataUnitsNewUnitDataPosition {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub x: String,
    pub y: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Officers {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(default)]
    pub int: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PlayerDataCommanderSkills {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "CommanderSkillData", default)]
    pub commander_skill_data: Vec<CommanderSkillData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CommanderSkillData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub index: String,
    pub id: String,
    #[serde(rename = "isActive")]
    pub is_active: String,
    #[serde(rename = "coolingRound")]
    pub cooling_round: String,
    #[serde(rename = "rangeItems")]
    pub range_items: RangeItems,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RangeItems {}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ActiveTechnologies {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "UnitData", default)]
    pub unit_data: Vec<ActiveTechnologiesUnitData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ActiveTechnologiesUnitData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub id: String,
    #[serde(default)]
    pub techs: Vec<ActiveTechnologiesUnitDataTechs>,
    #[serde(rename = "unlockedTechs")]
    pub unlocked_techs: ActiveTechnologiesUnitDataUnlockedTechs,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ActiveTechnologiesUnitDataTechs {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(default)]
    pub tech: Vec<ActiveTechnologiesUnitDataTechsTech>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ActiveTechnologiesUnitDataTechsTech {
    pub data: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ActiveTechnologiesUnitDataUnlockedTechs {}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Equipments {}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct EquipmentDatas {
    #[serde(rename = "EquipmentData", default)]
    pub equipment_data: Vec<EquipmentData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct EquipmentData {
    /// The item's ID.
    pub id: String,
    /// Its slot (`EQUIPMENT_SLOTS_FROM` on; older replays leave it out).
    pub index: String,
}

impl EquipmentDatas {
    /// Item IDs by slot.
    fn by_slot(&self) -> BTreeMap<&str, &str> {
        self.equipment_data
            .iter()
            .map(|e| (e.index.trim(), e.id.trim()))
            .filter(|(slot, id)| !slot.is_empty() && !id.is_empty())
            .collect()
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Shop {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "unlockedUnits")]
    pub unlocked_units: UnlockedUnits,
    #[serde(rename = "lockedUnits")]
    pub locked_units: LockedUnits,
    #[serde(rename = "BuyCount")]
    pub buy_count: String,
    #[serde(rename = "MaxUnlockCount")]
    pub max_unlock_count: String,
    #[serde(rename = "UnlockCount")]
    pub unlock_count: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UnlockedUnits {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(default)]
    pub int: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct LockedUnits {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(default)]
    pub int: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PlayerDataContraptions {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "ContraptionData", default)]
    pub contraption_data: Vec<PlayerDataContraptionsContraptionData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PlayerDataContraptionsContraptionData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub index: String,
    pub id: String,
    pub position: PlayerDataContraptionsContraptionDataPosition,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PlayerDataContraptionsContraptionDataPosition {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub x: String,
    pub y: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Bluepints {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(default)]
    pub int: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct EnergyTowerSkills {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub int: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct TowerStrengthenLevels {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(default)]
    pub int: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ActionRecords {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "MatchActionData", default)]
    pub match_action_data: Vec<MatchActionData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct MatchActionData {
    #[serde(rename = "type")]
    pub xsi_type: String,
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "ExtraPosition")]
    pub extra_position: Option<ExtraPosition>,
    #[serde(rename = "Position")]
    pub position: Option<PlayerRoundRecordActionRecordsMatchActionDataPosition>,
    /// Where a bought unit was placed (`PAD_BuyUnit`, newer replays; older ones place it by a
    /// later move).
    #[serde(rename = "position")]
    pub buy_position: Option<PlayerRoundRecordActionRecordsMatchActionDataPosition>,
    #[serde(rename = "EquipmentID")]
    pub equipment_id: Option<String>,
    /// The item slot a `PAD_UseEquipment` fills, in place of `EquipmentID`
    /// (`EQUIPMENT_SLOTS_FROM` on). Parsing turns it into `equipment_id` where the replay says
    /// which item the slot holds.
    #[serde(rename = "EIDX")]
    pub eidx: Option<String>,
    #[serde(rename = "ContraptionID")]
    pub contraption_id: Option<String>,
    #[serde(rename = "UnitIndex")]
    pub unit_index: Option<String>,
    #[serde(rename = "Positions")]
    pub positions: Option<Positions>,
    #[serde(rename = "SkillIndex")]
    pub skill_index: Option<String>,
    #[serde(rename = "Index")]
    pub index: Option<String>,
    #[serde(rename = "ID")]
    pub id: Option<String>,
    #[serde(rename = "TechID")]
    pub tech_id: Option<String>,
    #[serde(rename = "SkillID")]
    pub skill_id: Option<String>,
    #[serde(rename = "UIDX")]
    pub uidx: Option<String>,
    #[serde(rename = "UID")]
    pub uid: Option<String>,
    #[serde(rename = "moveUnitDatas")]
    pub move_unit_datas: Option<MoveUnitDatas>,
    #[serde(rename = "Time")]
    pub time: String,
    #[serde(rename = "LocalTime")]
    pub local_time: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExtraPosition {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub x: String,
    pub y: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PlayerRoundRecordActionRecordsMatchActionDataPosition {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub x: String,
    pub y: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Positions {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "MapVector", default)]
    pub map_vector: Vec<MapVector>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct MapVector {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub x: String,
    pub y: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct MoveUnitDatas {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "MoveUnitData", default)]
    pub move_unit_data: Vec<MoveUnitData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct MoveUnitData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "unitID")]
    pub unit_id: String,
    #[serde(rename = "unitIndex")]
    pub unit_index: String,
    pub position: MatchActionDataMoveUnitDatasMoveUnitDataPosition,
    #[serde(rename = "isRotate")]
    pub is_rotate: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct MatchActionDataMoveUnitDatasMoveUnitDataPosition {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub x: String,
    pub y: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct MatchDatas {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "MatchSnapshotData", default)]
    pub match_snapshot_data: Vec<MatchSnapshotData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct MatchSnapshotData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub round: String,
    #[serde(rename = "randomStateData")]
    pub random_state_data: RandomStateData,
    #[serde(rename = "reinforcePool")]
    pub reinforce_pool: ReinforcePool,
    #[serde(rename = "unitReinforceRounds")]
    pub unit_reinforce_rounds: UnitReinforceRounds,
    #[serde(rename = "lastFightResult")]
    pub last_fight_result: Option<LastFightResult>,
    /// Cards offered this round, one list per player (2.0+).
    #[serde(rename = "reinforceItems")]
    pub reinforce_items: SnapshotReinforceItems,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SnapshotReinforceItems {
    #[serde(rename = "ArrayOfInt")]
    pub per_player: Vec<IntList>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct IntList {
    pub int: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RoundFightResult {
    /// "Win", "Lose" or "Deuce", one per fight in order.
    #[serde(rename = "FightResultType")]
    pub results: Vec<String>,
}

/// First version whose round records list every fight's result (`roundFightResult`). From it
/// on, `preRoundFightResult` reads "Win" for both players in every round and is never used.
pub const FIGHT_RESULTS_LISTED_FROM: u32 = 2340;

/// First version (game 2.2.0) whose round records each list only the fights before their round:
/// the record for round N lists fights 1 to N-1, so no record lists the last fight's result. In
/// the three replays of this version on hand (2026-12-22), every record's list was the start of
/// the next one's.
pub const LAST_FIGHT_UNLISTED_FROM: u32 = 2409;

/// First version (game 2.2.0) whose units name their items by slot in the player's item list
/// (`equipmentDatas`) rather than by item ID, and whose `PAD_UseEquipment` names the slot it
/// fills (`EIDX`) rather than the item. Seen in the same three replays.
pub const EQUIPMENT_SLOTS_FROM: u32 = 2409;

/// A fight result the game writes: "Win", "Lose" or "Deuce". Anything else (a crafted or future
/// value) is unknown.
pub(crate) fn known_result(value: &str) -> Option<&'static str> {
    match value.trim() {
        "Win" => Some("Win"),
        "Lose" => Some("Lose"),
        "Deuce" => Some("Deuce"),
        _ => None,
    }
}

impl PlayerRecord {
    /// Every listed fight result in order (version 2340 on): the longest list any round record
    /// carries. Up to 2386 each record carries the same full list. From
    /// `LAST_FIGHT_UNLISTED_FROM` the lists grow a fight per round and the last fight is in
    /// none of them. In all 9 replays of version 2340 checked (2026-10-27), each lost fight
    /// matched a drop in reactor HP (110 of 110 fights), and the two players' lists were
    /// opposite fight for fight. Values aren't checked; see `known_result`.
    pub fn fight_results(&self) -> Option<&[String]> {
        self.player_round_records
            .player_round_record
            .iter()
            .map(|r| r.player_data.round_fight_result.results.as_slice())
            .filter(|results| !results.is_empty())
            .max_by_key(|results| results.len())
    }

    /// Whether the player conceded during the last round's deployment (`PAD_GiveUp` before
    /// they finished deploying). That round's fight never happened, and they lost.
    pub fn gave_up_deploying(&self) -> bool {
        let Some(last) = self.player_round_records.player_round_record.last() else {
            return false;
        };
        for action in &last.action_records.match_action_data {
            match action.xsi_type.trim_start_matches("PAD_") {
                "FinishDeploy" => return false,
                "GiveUp" => return true,
                _ => {}
            }
        }
        false
    }

    /// The highest round number recorded.
    pub(crate) fn last_round(&self) -> Option<u32> {
        self.player_round_records
            .player_round_record
            .iter()
            .filter_map(|r| r.round.trim().parse().ok())
            .max()
    }
}

impl BattleRecord {
    pub(crate) fn version_number(&self) -> u32 {
        self.version.trim().parse().unwrap_or(0)
    }

    /// From `EQUIPMENT_SLOTS_FROM`, turn item slots into item IDs, so that everything after
    /// parsing reads item IDs as in older replays. A unit's slot is looked up in its own
    /// round's list. The slot a `PAD_UseEquipment` fills is new that round: it first appears
    /// in the next round's list. A slot that can't be looked up is dropped; the item used in
    /// the last round, which no later list records, is lost that way.
    pub(crate) fn resolve_equipment_slots(&mut self) {
        if self.version_number() < EQUIPMENT_SLOTS_FROM {
            return;
        }
        for player in &mut self.player_records.player_record {
            let records = &mut player.player_round_records.player_round_record;
            let lists: BTreeMap<u32, BTreeMap<String, String>> = records
                .iter()
                .filter_map(|r| {
                    let list = r
                        .player_data
                        .equipment_datas
                        .by_slot()
                        .into_iter()
                        .map(|(slot, id)| (slot.to_owned(), id.to_owned()))
                        .collect();
                    Some((r.round.trim().parse().ok()?, list))
                })
                .collect();
            for record in records.iter_mut() {
                let round: Option<u32> = record.round.trim().parse().ok();
                let this = round.and_then(|r| lists.get(&r));
                let next = round
                    .and_then(|r| r.checked_add(1))
                    .and_then(|r| lists.get(&r));
                for unit in &mut record.player_data.units.new_unit_data {
                    unit.equipments.equipment.retain_mut(|item| {
                        match this.and_then(|list| list.get(item.data.trim())) {
                            Some(id) => {
                                item.data = id.clone();
                                true
                            }
                            None => false,
                        }
                    });
                }
                for action in &mut record.action_records.match_action_data {
                    let Some(slot) = action.eidx.as_deref().map(str::trim) else {
                        continue;
                    };
                    if action.equipment_id.is_none() {
                        action.equipment_id = next
                            .and_then(|list| list.get(slot))
                            .or_else(|| this.and_then(|list| list.get(slot)))
                            .cloned();
                    }
                }
            }
        }
    }

    /// Whether the last recorded round's fight happened. It didn't when a player conceded
    /// during its deployment; the last fight is then the one before.
    pub fn last_round_fought(&self) -> bool {
        !self
            .player_records
            .player_record
            .iter()
            .any(PlayerRecord::gave_up_deploying)
    }

    /// Whether a two-player match from version 2340 on ended with a concession during its last
    /// fight. The player who conceded is listed "Lose" for that fight and the other "Deuce": the
    /// fight never finished. Battle 20261217--67703765 reads this way, and the game's log for it
    /// records the opponent giving up with the other player the winner.
    pub fn conceded_during_last_fight(&self) -> bool {
        if self.version_number() < FIGHT_RESULTS_LISTED_FROM {
            return false;
        }
        let last: Vec<Option<&'static str>> = self
            .player_records
            .player_record
            .iter()
            .map(|p| {
                let last = p.last_round()?;
                known_result(p.fight_results()?.get(last.checked_sub(1)? as usize)?)
            })
            .collect();
        matches!(
            last.as_slice(),
            [Some("Lose"), Some("Deuce")] | [Some("Deuce"), Some("Lose")]
        )
    }

    /// Each player's match result, in `player_records` order: `Some(true)` won, `Some(false)`
    /// lost, `None` unknown (a draw, an unknown value, or nothing to judge by).
    ///
    /// - A player who conceded during deployment lost, and everyone else won.
    /// - A two-player match that ended with a concession during the last fight: the player
    ///   listed "Deuce" for it won (`conceded_during_last_fight`).
    /// - From version 2340: the listed result of the last fight that happened.
    /// - Before: the last record's `pre_round_fight_result`, which is the result of the fight
    ///   before the last round. The match is judged by it, as it always has been here. A last
    ///   record of round 1 or earlier has no fight before it to judge by.
    pub fn match_results(&self) -> Vec<Option<bool>> {
        let players = &self.player_records.player_record;
        if players.iter().any(PlayerRecord::gave_up_deploying) {
            return players
                .iter()
                .map(|p| Some(!p.gave_up_deploying()))
                .collect();
        }
        let version = self.version_number();
        let conceded_fighting = self.conceded_during_last_fight();
        players
            .iter()
            .map(|p| {
                let last = p.last_round()?;
                if version >= FIGHT_RESULTS_LISTED_FROM {
                    let result = p.fight_results()?.get(last.checked_sub(1)? as usize)?;
                    return match known_result(result)? {
                        "Win" => Some(true),
                        "Lose" => Some(false),
                        "Deuce" if conceded_fighting => Some(true),
                        _ => None,
                    };
                }
                // The result is read off the record for the last round, which needs the round
                // before it recorded too: Competition replays that keep only round 0 and one late
                // round say "Win" for every player.
                let recorded = |round: u32| {
                    p.player_round_records
                        .player_round_record
                        .iter()
                        .any(|r| r.round.trim().parse::<u32>().ok() == Some(round))
                };
                if last <= 1 || !recorded(last - 1) {
                    return None;
                }
                let record = p.player_round_records.player_round_record.last()?;
                Some(record.player_data.pre_round_fight_result.trim() == "Win")
            })
            .collect()
    }

    /// Whether the replay says who won: the winners are as many as the mode has (one in 1v1 and
    /// brawls, a team of two in 2v2). Players whose result is unknown lost, then; brawls leave
    /// some eliminated players' results unknown. A match that isn't settled can't count toward
    /// any win rate.
    pub fn results_settled(&self) -> bool {
        let results = self.match_results();
        let winners = results.iter().filter(|r| **r == Some(true)).count();
        match self.battle_info.match_mode.trim() {
            "VS_1_1" | "VS_4_Scuffle" => winners == 1,
            "VS_2_2" => winners == 2,
            _ => winners >= 1,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RandomStateData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "randomStates")]
    pub random_states: RandomStates,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RandomStates {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "unsignedLong", default)]
    pub unsigned_long: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ReinforcePool {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(default)]
    pub int: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UnitReinforceRounds {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(default)]
    pub int: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct LastFightResult {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Reports")]
    pub reports: Reports,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Reports {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "FightReport", default)]
    pub fight_report: Vec<FightReport>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FightReport {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "Contraptions")]
    pub contraptions: FightReportContraptions,
    #[serde(rename = "unitDatas")]
    pub unit_datas: FightReportUnitDatas,
    #[serde(rename = "CommanderSkills")]
    pub commander_skills: FightReportCommanderSkills,
    #[serde(rename = "Score")]
    pub score: String,
    #[serde(rename = "DeadScore")]
    pub dead_score: String,
    #[serde(rename = "DestroyedCrystalCount")]
    pub destroyed_crystal_count: String,
    #[serde(rename = "AliveMechCount")]
    pub alive_mech_count: String,
    #[serde(rename = "FightRecord")]
    pub fight_record: FightRecord,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FightReportContraptions {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "ContraptionData", default)]
    pub contraption_data: Vec<FightReportContraptionsContraptionData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FightReportContraptionsContraptionData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub index: String,
    pub id: String,
    pub position: FightReportContraptionsContraptionDataPosition,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FightReportContraptionsContraptionDataPosition {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub x: String,
    pub y: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FightReportUnitDatas {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "NewUnitData", default)]
    pub new_unit_data: Vec<UnitDatasNewUnitData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UnitDatasNewUnitData {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub id: String,
    #[serde(rename = "Index")]
    pub index: String,
    #[serde(rename = "RoundCount")]
    pub round_count: String,
    #[serde(rename = "Durability")]
    pub durability: String,
    #[serde(rename = "Exp")]
    pub exp: String,
    #[serde(rename = "Level")]
    pub level: String,
    #[serde(rename = "Position")]
    pub position: FightReportUnitDatasNewUnitDataPosition,
    #[serde(rename = "EquipmentID")]
    pub equipment_id: String,
    /// Newer replays: one entry per equipped item.
    pub equipments: UnitEquipments,
    #[serde(rename = "IsRotate")]
    pub is_rotate: String,
    #[serde(rename = "SellSupply")]
    pub sell_supply: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FightReportUnitDatasNewUnitDataPosition {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    pub x: String,
    pub y: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FightReportCommanderSkills {}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FightRecord {}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ReinforceItems {}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BattleInfo {
    #[serde(rename = "$text")]
    pub text: Option<String>,
    #[serde(rename = "StartTime")]
    pub start_time: String,
    #[serde(rename = "SystemSeed")]
    pub system_seed: String,
    #[serde(rename = "BattleID")]
    pub battle_id: String,
    #[serde(rename = "PrepareTime")]
    pub prepare_time: String,
    #[serde(rename = "DeployTime")]
    pub deploy_time: String,
    #[serde(rename = "FightTime")]
    pub fight_time: String,
    #[serde(rename = "MapID")]
    pub map_id: String,
    #[serde(rename = "MaxRound")]
    pub max_round: String,
    #[serde(rename = "BlueprintIncreaseSupply")]
    pub blueprint_increase_supply: String,
    #[serde(rename = "EnableAdvanceTeam")]
    pub enable_advance_team: String,
    #[serde(rename = "EnableReinforcement")]
    pub enable_reinforcement: String,
    #[serde(rename = "GameMode")]
    pub game_mode: String,
    #[serde(rename = "MatchMode")]
    pub match_mode: String,
    #[serde(rename = "ScoreMode")]
    pub score_mode: String,
    #[serde(rename = "HostID")]
    pub host_id: String,
    #[serde(rename = "CloseUnitReinforce")]
    pub close_unit_reinforce: String,
    #[serde(rename = "SurviveModeDifficulty")]
    pub survive_mode_difficulty: String,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct UnitEquipments {
    pub equipment: Vec<UnitEquipment>,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct UnitEquipment {
    pub data: String,
}

impl UnitEquipments {
    /// Equipment IDs from either the old single `EquipmentID` field or the newer list.
    pub fn ids<'a>(&'a self, legacy_id: &'a str) -> impl Iterator<Item = &'a str> {
        std::iter::once(legacy_id)
            .chain(self.equipment.iter().map(|e| e.data.as_str()))
            .filter(|id| !id.is_empty() && *id != "0")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture(name: &str) -> BattleRecord {
        BattleRecord::new_from_file(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures")
                .join(name),
            false,
        )
        .unwrap()
    }

    fn slots(items: &[(&str, &str)]) -> EquipmentDatas {
        EquipmentDatas {
            equipment_data: items
                .iter()
                .map(|(index, id)| EquipmentData {
                    id: (*id).into(),
                    index: (*index).into(),
                })
                .collect(),
        }
    }

    /// From 2409 a unit's item is a slot in its round's item list, and `PAD_UseEquipment` names
    /// the slot it fills, which the next round's list holds. Slot 0 is an item, not "none".
    #[test]
    fn test_item_slots_resolve_to_item_ids() {
        let mut record = fixture("battle_record_2340.xml");
        record.version = "2409".into();
        let records = &mut record.player_records.player_record[0]
            .player_round_records
            .player_round_record;
        let (two, three) = {
            let at = |n: &str| records.iter().position(|r| r.round.trim() == n).unwrap();
            (at("2"), at("3"))
        };
        records[two].player_data.equipment_datas = slots(&[("0", "13030009"), ("1", "13030001")]);
        records[three].player_data.equipment_datas =
            slots(&[("0", "13030009"), ("1", "13030001"), ("2", "13030523")]);
        let units = &mut records[two].player_data.units.new_unit_data;
        assert!(units.len() >= 3);
        for (unit, slot) in units.iter_mut().zip(["0", "1", "7"]) {
            unit.equipment_id = String::new();
            unit.equipments.equipment = vec![UnitEquipment { data: slot.into() }];
        }
        let action = &mut records[two].action_records.match_action_data[0];
        action.equipment_id = None;
        action.eidx = Some("2".into());

        record.resolve_equipment_slots();
        let round = &record.player_records.player_record[0]
            .player_round_records
            .player_round_record[two];
        let items: Vec<Vec<&str>> = round.player_data.units.new_unit_data[..3]
            .iter()
            .map(|u| u.equipments.ids(&u.equipment_id).collect())
            .collect();
        // Slot 7 isn't in the list: dropped rather than read as an item ID.
        assert_eq!(items, vec![vec!["13030009"], vec!["13030001"], vec![]]);
        assert_eq!(
            round.action_records.match_action_data[0]
                .equipment_id
                .as_deref(),
            Some("13030523")
        );

        // Older replays keep their item IDs as written.
        let mut old = fixture("battle_record_2340.xml");
        let unit = &mut old.player_records.player_record[0]
            .player_round_records
            .player_round_record[two]
            .player_data
            .units
            .new_unit_data[0];
        unit.equipments.equipment = vec![UnitEquipment {
            data: "13030010".into(),
        }];
        old.resolve_equipment_slots();
        let unit = &old.player_records.player_record[0]
            .player_round_records
            .player_round_record[two]
            .player_data
            .units
            .new_unit_data[0];
        assert_eq!(unit.equipments.equipment[0].data, "13030010");
    }
}
