use engage::app::{DisposData, Gender, IBitField32, IDisposDataMethods, IGameUserDataMethods, IPersonDataMethods, IStructBase, IStructDataArray_1Methods, IUnitMethods, PersonData, SkillData, Unit, UnitFor, UnitPool};
use engage::List_1Ext;
use unity::Cast;
use crate::{dvc::PersonPool, DVCVariables, utils::{il2str, to_opt}};

pub fn for_each_unit(force_mask: u32, function: impl Fn(Unit)){
    if let Some(unit) = to_opt(UnitPool::get_first(force_mask, 0)) {
        function(unit);
        let mut next = UnitFor::get_next(unit);
        while !next.is_null() {
            function(next);
            next = UnitFor::get_next_2(next, force_mask);
        }
    }
}
pub fn is_leader(unit: Unit) -> bool { unit.has_skill(SkillData::s_leader_skill()) }
pub fn try_get_dispos_data(unit: Unit) -> Option<DisposData> {
    let dispos_x = unit.get_dispos_x() as i8;
    let dispos_z = unit.get_dispos_z() as i8;
    let unit_pid = unit.get_pid().to_rust_string();
    let diff_flag = 1 << DVCVariables::user_data().get_difficulty(true).value;
    DisposData::get_list().base().iter().flat_map(|i|
        i.base().base().iter()
    ).find(|d|
        il2str(d.get_pid()).is_some_and(|pid| pid == unit_pid) &&
            d.get_dispos_x() == dispos_x && d.get_dispos_y() == dispos_z &&
            d.get_flag().m_value() & diff_flag != 0
    )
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