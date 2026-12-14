use super::*;
pub use engage::{
    combat::{character::*, characterappearance::*},
    app::{Gender, godunit::*, assettable::*}
};
use engage::{
    app::{mapmind::*, UnitPool},
    combat::{animasset::*, ICharacterAnimset, ICharacterAssetT_1Methods},
};
pub use outfit_core::*;
use outfit_core::{PersonalDressData, anim::AnimData, Randomizer};
use crate::{
    gamedata::{PersonPool},
    utils::to_opt,
    dvc::{
        asset::{
            dress::change_color_by_rng,
        },
    }
};
pub mod dress;
pub mod transform;
pub mod emblem;
pub mod color;
pub mod facethumb;
pub mod gmapunit;
pub mod other;
pub use other::SEARCH_LIST;

#[skyline::hook(offset=0x01bb4180)]
pub fn asset_table_setup_person(
    this: AssetTable_Result,
    mode: i32,
    person:PersonData,
    conditions: Array<Il2CppString>,
    method_info: OptionalMethod
) -> AssetTable_Result
{
    if person.is_null() { return call_original!(this, mode, person, conditions, method_info); }
    let pid = person.get_pid().to_rust_string();
    if pid.contains("PID_デモ用_視線設定用") || person.get_gender().value == 0 { return call_original!(this, mode, person, conditions, method_info); }
    let hash = person.hash();
    let result = 
    if PersonPool::DIVINE_LUEUR.contains(&hash) && PersonPool::get_replacement_index(0, false).is_some_and(|v| v != 0){
        let hero = UnitPool::get_hero(false);
        let result =
            if !hero.is_null() { call_original!(this, mode, hero.get_person(), conditions, method_info) }
            else { call_original!(this, mode, person, conditions, method_info) };
        this.set_pid(person.get_pid());
        result
    }
    else if PersonPool::VEYRES.contains(&pid.as_str()) {
        if let Some(replacement) = PersonPool::get_npc_veyle_replacement(person, true){
            let result = call_original!(this, mode, replacement, conditions, method_info);
            this.set_pid(person.get_pid());
            result
        }
        else { call_original!(this, mode, person, conditions, method_info) }
    }
    else if PersonPool::is_playable(person) {
        let result = call_original!(this, mode, person, conditions, method_info);
        if let Some(data) = UnitAssetMenuData::get_by_person_data(person.hash(), true) {
            data.set_result(result, mode, false, false);
        }
        result
    }
    else if let Some(r_person) = PersonPool::get_enemy_player_replacement(person, true) {
        let result = call_original!(this, mode, r_person, conditions, method_info);
        this.set_pid(person.get_pid());
        result
    }
    else {  call_original!(this, mode, person, conditions, method_info) };
    result
}

#[skyline::hook(offset=0x01bb2430)]
pub fn asset_table_result_setup_hook(
    this: AssetTable_Result,
    mode: i32,
    unit: Unit,
    equipped: ItemData,
    conditions: Array<Il2CppString>,
    method_info: OptionalMethod) -> AssetTable_Result
{
    if unit.is_null() || unit.get_person().is_null() {
        let result: AssetTable_Result = call_original!(this, mode, unit, equipped, conditions, method_info);
        result.commit(AssetTable_Modes{value: mode % 10});
        result.replace(AssetTable_Modes{value: mode % 10});
        return result;
    }
    if mode == 3 && unit.get_person().hash() == PersonPool::LUEUR {
        let result: AssetTable_Result = call_original!(this, mode, unit, equipped, conditions, method_info);
        result.commit(AssetTable_Modes::gmap());
        return result;
    }
    let result: AssetTable_Result = call_original!(this, if mode == 3 { 1 } else { mode }, unit, equipped, conditions, method_info);
    if unit.get_force_mask() & 2 != 0 {
        let target = unit.get_fortune_target();
        if !target.is_null() {
            AssetFlags::set_person_conditions(target, true);
            let is_dead = to_opt(UnitPool::get_from_person(target, false)).is_some_and(|v| v.is_dead());
            AssetFlags::set_condition_key("AID_異形兵", is_dead);
        }
    }
    let conditions = dress::commit_for_unit_dress(result, if mode == 3 { 1 } else { mode }, unit, equipped, conditions);
    if mode == 3 { gmapunit::edit_result_for_gmap(result); }
    else if conditions.flags.contains(AssetFlags::EngageTiki) || unit.get_job().get_jid().to_rust_string().contains("紋章士") ||
        (conditions.flags.contains(AssetFlags::MapTransform) && mode == 1) || conditions.flags.contains(AssetFlags::Monster)
    {
        return result;
    }
    else if conditions.flags.contains(AssetFlags::EngageAttack) && mode == 2 {
        if !equipped.is_null() {
            if equipped.get_kind().value < 9 {
                let item_hash = equipped.hash();
                if let Some(data) = get_outfit_data().item.iter().find(|i| i.hash == item_hash){
                    data.apply(result);
                }
            }
        }
    }
    else if conditions.emblem_unit {}
    else {  // anim correction
        if conditions.flags.contains(AssetFlags::EngageTiki) { return result; }
        get_outfit_data().correct_anims(result, unit, conditions.profile_flag, &conditions);
    }
    result
}

#[skyline::hook(offset= 0x2b0ed80)]
pub fn appearance_create_from_result_2(this: AssetTable_Result, map_distance: i32, o: OptionalMethod) -> CharacterAppearance {
    let appearance: CharacterAppearance = call_original!(this, map_distance, o);
    if !appearance.is_null() {
        if !this.get_pid().is_null() {
            let person = PersonData::get(this.get_pid());
            if !person.is_null() {
                if to_opt(UnitPool::get_from_person(person, false)).is_some_and(|p| p.is_hero() && p.is_engaging_2() && to_opt(p.get_god_unit()).is_some_and(|h| h.is_hero())){
                    unity::field_set_value_at_offset::<i32>(appearance, 0xd4, 1);
                }
                else { unity::field_set_value_at_offset::<i32>(appearance, 0xd4, person.hash()); }
            }
            else {
                let god = GodData::get(this.get_pid());
                if !god.is_null() {
                    unity::field_set_value_at_offset::<i32>(appearance, 0xd4, god.hash());
                        let anim_set = appearance.get_anim_set();
                        let female = this.get_dress_model().to_rust_string().contains("F_c");
                        if !anim_set.is_null() {
                            let set = emblem::get_random_engaging(female);
                            let anim = format!("uAnim_{}", set);
                            if god.get_flag().m_value() & 32 != 0 {
                                if anim_set.engage3().is_null() || utils::il2str(anim_set.engage3().get_name()).is_none_or(|v| v.contains("Tsf")){
                                    let asset = AnimAsset::new_2(anim.into());
                                    asset.set_hash(0x143dd064);
                                    anim_set.set_engage3(asset);
                                }
                            }
                            else {
                                if anim_set.engage1().is_null() || utils::il2str(anim_set.engage1().get_name()).is_none_or(|v| v.contains("Tsf")){
                                    let asset = AnimAsset::new_2(anim.into());
                                    asset.set_hash(-0x5cc4eb8);
                                    anim_set.set_engage1(asset);
                                }
                            }
                        }
                    // }
                }
            }
        }
    }
    appearance
}
pub fn new_accessory(locator: impl Into<Il2CppString>, model: impl Into<Il2CppString>) -> AssetTable_Accessory {
    let acc = AssetTable_Accessory::new();
    acc.set_locator(locator.into());
    acc.set_model(model.into());
    acc
}