use super::*;
pub use engage::app::{godunit::*, unitai::*, Gender, godpool::*, unitedit::*, };
use engage::{
    app::{
        Random_2, AIValue_Order, GodGrowthData,
        IGodBond, IGodGrowthDataMethods, IUnitItemMethods,
        Map,
        SkillData,
    },
    GameVariableManager,
    List_1Ext,
    Mess,
};
use engage::app::AIValue;
use outfit_core::Randomizer;

pub mod ai;
pub mod item;
pub mod util;
pub mod job;
pub mod grow;
pub mod weapon_mask;
pub mod learn_skill;

pub use weapon_mask::*;
pub use util::*;
use crate::{
    gamedata::{EmblemPool, JobDataBase},
    dvc::unit::{grow::adjust_recruitment_stats, item::{add_item_no_dup_by_iid, adjust_unit_items}},
    utils::{clamp_value, to_opt}
};
use crate::dvc::autolevel::try_change_unit_tier_for_scale;
use crate::dvc::unit::item::{add_item_no_dup, random_items_drops};

#[unity::hook("App", "Unit", "CreateImpl2")]
pub fn unit_create_impl_2_hook(this: Unit, method_info: OptionalMethod) {
    call_original!(this, method_info);
}
pub fn set_enemy_adjustment(unit: Unit, adjustment: i32) {
    if unit.get_person().get_asset_force().value != 0 {
        unit.set_skill_point(0);
        unity::field_set_value_at_offset(unit, 0x1be, adjustment as i8);
        unity::field_set_value_at_offset(unit, 0x1bf, true);
    }
}
pub fn get_enemy_adjustment(unit: Unit) -> Option<i32> {
    if unity::field_get_value_at_offset::<bool>(unit, 0x1bf) && unit.get_person().get_asset_force().value != 0 {
        Some(unity::field_get_value_at_offset::<i8>(unit, 0x1be) as i32)
    }
    else { None }
}
fn enemy_rate_check(value: i32, leader: bool) -> bool { value == 10 && leader || (value > 10 && Random_2::get_system().get_value_2(100) < value)}