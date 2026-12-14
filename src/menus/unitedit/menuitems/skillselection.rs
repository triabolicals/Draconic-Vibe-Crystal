use engage::{
    app::{
        accessorymenuitem::*,
        BasicMenuItem, BasicMenu_Result,
        IBasicMenu, IBasicMenuItem, IBasicMenuItemMethods, IBasicMenuMethods,
        IShopUnitSelectMenuItemMethods, ISkillArray,
        ISkillArrayMethods, ISkillDataMethods,
        IStructBase, IStructData_1Methods,
        ItemData, SkillData, SkillData_Categorys,
    },
    system::collections::generic::IDictionary_2Methods,
    Mess,
    List_1Ext,
    prelude::List_1
};
use unity::{Cast, FromIlInstance, Il2CppString, IlNull};
use crate::dvc::GameData;
use crate::menus::unitedit::uniteditmenu::{UnitEditMenu, UnitEditMenuKind};

#[unity::inject(
	namespace = "",
	name = "UnitEditMenu.SkillMenuItem",
	parent= AccessoryMenuItem
)]
pub struct SkillMenuItem {
    pub skill_array_index: i32,
    pub skill: SkillData,
}
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SkillSelectionList {
    Normal,
    Flags,
    ItemEquip,
}
impl From<i32> for SkillSelectionList {
    fn from(item: i32) -> Self {
        match item {
            1 => SkillSelectionList::Flags,
            2 => SkillSelectionList::ItemEquip,
            _ => SkillSelectionList::Normal,
        }
    }
}
impl Into<i32> for SkillSelectionList {
    fn into(self) -> i32 {
        match self {
            SkillSelectionList::Normal => 0,
            SkillSelectionList::Flags => 1,
            SkillSelectionList::ItemEquip => 2,
        }
    }
}

#[unity::injected_methods]
impl SkillMenuItem {
    #[override_virtual(name="ACall")]
    pub fn a_call(self) -> BasicMenu_Result {
        if let Some(menu) = self.m_menu().try_cast::<UnitEditMenu>(){
            if menu.get_kind() == UnitEditMenuKind::Skill {
                self.to_skill_select();
                BasicMenu_Result::se_decide()
            }
            else {
                let skill_array = menu.edit_data().skill();
                let index = self.skill_array_index();
                if index >= 0 { skill_array.replace(self.skill_array_index(), self.skill(), SkillData_Categorys::person()); }
                else { skill_array.add_2(self.skill(), SkillData_Categorys::person(), 0); }
                self.to_skill_edit();
                BasicMenu_Result::se_decide()
            }
        }
        else { BasicMenu_Result::se_cursor() }
    }
    #[override_virtual(name="BCall")]
    pub fn b_call(self) -> BasicMenu_Result {
        if let Some(menu) = self.m_menu().try_cast::<UnitEditMenu>() {
            if menu.get_kind() == UnitEditMenuKind::Skill { BasicMenu_Result::close_cancel() }
            else {
                self.to_skill_edit();
                BasicMenu_Result::se_cancel()
            }
        }
        else { BasicMenu_Result::close_cancel() }
    }
    #[override_virtual(name="MinusCall")]
    pub fn minus_call(self) -> BasicMenu_Result {
        let index = self.skill_array_index();
        if index == -1 { BasicMenu_Result::se_miss() }
        else if let Some(menu) = self.m_menu().try_cast::<UnitEditMenu>(){
            if menu.get_kind() == UnitEditMenuKind::Skill {
                let skill_array = menu.edit_data().skill();
                skill_array.remove_3(self.skill());
                self.to_skill_edit();
                BasicMenu_Result::se_cancel()
            }
            else { BasicMenu_Result::pass() }
        }
        else { BasicMenu_Result::pass() }
    }
    #[override_virtual(name="GetName")]
    pub fn get_name(self) -> Il2CppString {
        if self.skill().is_null() || self.skill().index() == 0 { "(None)".into() }
        else {
            let skill = self.skill();
            let hash = skill.hash();
            let skill_pool = &GameData::get().skill_pool;
            if let Some(item) = skill_pool.item_equip_conditions.iter().find(|s| s.0 == hash).map(|s| ItemData::try_get_from_hash(s.1)){
                format!("Can equip {}", Mess::get(item.get_name())).into()
            }
            else if let Some((_, str)) = skill_pool.hidden_skills.iter().find(|s| s.0 == hash){
                str.into()
            }
            else {
                let name = skill.get_name();
                if name.is_null() { skill.get_prefixless_sid() }
                else {
                    let skill_name = Mess::get(name);
                    if skill_name.is_empty() { skill.get_prefixless_sid() }
                    else { skill_name }
                }
            }
        }
    }
    #[override_virtual(name="OnSelect")]
    pub fn on_select(self) {
        IBasicMenuItemMethods::on_select(self);
        if let Some(menu) = self.m_menu().try_cast::<UnitEditMenu>() {

        }
    }
}
impl SkillMenuItem {
    pub fn new(skill: SkillData, skill_array_index: i32) -> Self {
        let item = Self::instantiate().unwrap();
        IBasicMenuItemMethods::ctor(item);
        item.set_skill(skill);
        item.set_skill_array_index(skill_array_index);
        item
    }
    pub fn to_skill_edit(self) {
        if let Some(menu) = self.m_menu().try_cast::<UnitEditMenu>() {
            let skill_array = menu.edit_data().skill();
            let list = List_1::<BasicMenuItem>::new();
            skill_array.m_list().iter().enumerate().for_each(|(i, m)| {
                let m = m.clone().get_skill();
                if m.index() != 0 { list.add(Self::new(m, i as i32).into()); }
            });
            list.add(Self::new(SkillData::get_2(0), -1).into());
            menu.set_m_full_menu_item_list(list);
            menu.set_kind(UnitEditMenuKind::Skill);
            menu.rebuild_instant(false);
        }
    }
    pub fn to_skill_select(self) {
        if let Some(menu) = self.m_menu().try_cast::<UnitEditMenu>(){
            let skill_array = menu.edit_data().skill();
            if menu.get_kind() == UnitEditMenuKind::Skill {
                let exclude = skill_array.m_list().iter().map(|x| (x.value as i32) & 0xFFF).collect::<Vec<_>>();
                let list = Self::get_menu_items(SkillSelectionList::Normal, self.skill_array_index(), &exclude);
                menu.set_m_full_menu_item_list(list);
                menu.set_kind(UnitEditMenuKind::SkillSelection(0));
                menu.rebuild_instant(false);
            }
        }
    }
    pub fn get_menu_items(k: SkillSelectionList, skill_array_index: i32, exclude: &Vec<i32>) -> List_1::<BasicMenuItem> {
        let list = List_1::<BasicMenuItem>::new();
        let skill_pool = &GameData::get().skill_pool;
        list.add(Self::new(SkillData::get_2(0), skill_array_index).into());
        match k {
            SkillSelectionList::Normal => {
                skill_pool.non_upgrades.iter().map(|&hash| SkillData::try_get_from_hash(hash))
                    .for_each(|skill|{
                        if !exclude.contains(&skill.index()) {
                            let item = Self::new(skill, skill_array_index);
                            list.add(item.into());
                        }
                    });
            }
            SkillSelectionList::Flags => {
                skill_pool.hidden_skills.iter().map(|&hash| SkillData::try_get_from_hash(hash))
                    .for_each(|skill|{
                        if !exclude.contains(&skill.index()) {
                            list.add(Self::new(skill, skill_array_index.into()));
                        }
                    });
            }
            SkillSelectionList::ItemEquip => {
                GameData::get().skill_pool.item_equip_conditions.iter()
                    .map(|v| (SkillData::try_get_from_hash(v.0), ItemData::try_get_from_hash(v.1)))
                    .for_each(|(skill, item)|{
                        if !exclude.contains(&skill.index()) { list.add(Self::new(skill, skill_array_index.into())); }
                    });
            }
        }
    }
}
