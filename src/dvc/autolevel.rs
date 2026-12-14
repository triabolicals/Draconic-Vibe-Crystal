use super::*;
use crate::{
    dvc::{
        unit::{
            *,
            grow::{get_scaling_level},
            item::adjust_unit_items
        }
    },
};
pub fn adjust_player_unit_level_scale(unit: Unit, target_level: i32) {
    if unit.get_job().is_high() {
        if target_level <= 20 {
            unit.set_level(1);
            unit.set_internal_level(target_level - 1);
        } else {
            unit.set_level(target_level - 20);
            unit.set_internal_level(20);
        }
    }
    else {
        let max_lvl = unit.get_job().get_max_level() as i32;
        if target_level > max_lvl {
            unit.set_level(max_lvl);
            unit.set_internal_level(max_lvl - target_level);
        }
        else {
            unit.set_level(target_level);
            unit.set_m_internal_level(0);
        }
    }
}
pub fn adjust_player_level_recruitment(unit: Unit, lvl: i32, il: i32) {
    if unit.get_job().is_high() {
        let total = lvl + il;
        if lvl > 20 && (il == 0 || total > 20) {
            unit.set_level(total - 20);
            unit.set_internal_level(20);
        }
        else {
            unit.set_level(lvl);
            unit.set_internal_level(il);
        }
    }
    else {
        let max_lvl = unit.get_job().get_max_level() as i32;
        let total = lvl + il;
        if total <= max_lvl {
            unit.set_level(total);
            unit.set_internal_level(0);
        }
        else {
            unit.set_level(max_lvl);
            unit.set_internal_level(max_lvl - total);
        }
    }
}
pub fn try_change_unit_tier_for_scale(unit: Unit) {
    if let Some(level) = get_scaling_level() {
        let job = unit.get_person().get_job();
        let current_job = unit.get_job();
        if job.is_high() && level <= 20 {
            if !unit.has_private_skill("SID_リーダー") && current_job.is_high(){
                if let Some(base) = JobDataBase::get().get_reclass_job(unit, current_job, ClassTier::Base) {
                    unit.set_job(base);
                    unit.update_weapon_mask();
                    unit.set_weapon_mask_from_parson();
                    assign_selected_weapon_mask_by_apt(unit, None);
                    adjust_unit_items(unit);
                    item::adjust_missing_weapons(unit);
                }
            }
        }
        else if current_job.is_low() && level >= 20 && current_job.has_high_jobs() {
            if let Some(promoted) = JobDataBase::get().get_reclass_job(unit, current_job, ClassTier::Promoted) {
                unit.set_job(promoted);
                unit.update_weapon_mask();
                unit.set_weapon_mask_from_parson();
                assign_selected_weapon_mask_by_apt(unit, None);
                adjust_unit_items(unit);
                item::adjust_missing_weapons(unit);
            }
        }
    }
}