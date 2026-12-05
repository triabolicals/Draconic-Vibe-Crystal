use engage::app::{Gender, IPersonDataMethods, IStructBase, IUnitMethods, PersonData, Unit, UnitFor, UnitPool};
use unity::Cast;
use crate::dvc::PersonPool;
use crate::utils::to_opt;

pub fn for_each_unit(force_mask: u32, function: impl Fn(Unit)){
    if let Some(unit) = crate::utils::to_opt(UnitPool::get_first(force_mask, 0)) {
        function(unit);
        let mut next = UnitFor::get_next(unit);
        while !next.is_null() {
            function(next);
            next = UnitFor::get_next_2(next, force_mask);
        }
    }
}
pub fn get_enemy_unit_appearance_list() -> Vec<PersonData> {
    PersonPool::get().playable.iter().enumerate()
        .filter(|v| v.0 >= 41 || to_opt(UnitPool::get_from_person(v.1.get_person_data(), false)).is_some_and(|v| v.is_dead()))
        .filter_map(|v| // persons that are Alear/Derived from Alear/match class gender restrictions
            if v.0 >= 41 {
                v.1.get_replacement(false).filter(|p|   // Not recruit/Dead +
                    to_opt(UnitPool::get_from_person(*p, false)).is_none_or(|v| v.is_dead())
                )
            }
            else { Some(v.1.get_person_data()) }
        ).collect::<Vec<PersonData>>()
}
pub fn gender_restrict(gender: Option<Gender>, p: PersonData) -> bool {
    gender.is_none_or(|g| g == p.get_dress_gender() || is_lueur(p))
}

pub fn is_lueur(p: PersonData) -> bool { p.hash() == PersonPool::LUEUR || p.is_derived_hero() }