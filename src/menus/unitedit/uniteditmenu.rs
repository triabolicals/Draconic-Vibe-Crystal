use outfit_core::{IComponentMethods};
use engage::{
    app::{
        basicmenu::*,
        AccessoryDetailInfoWindow, AccessoryEquipmentInfo, 
        AccessoryShopChangeMenuContent, AccessoryShopChangeRoot,
        BasicMenu, BasicMenuContent, BasicMenuItem,
        ProcInst, ResourceManager_2, Unit,
        IAccessoryEquipmentInfoMethods, IBasicMenuItemMethods, IProcInstMethods, ISkillArray,
        IStructBase, IStructData_1Methods, IUnitMethods,
        SkillData
    },
    List_1Ext,
    prelude::List_1,
    unity_engine::*,
};
use unity::{Cast, ClassIdentity, FromIlInstance, SystemType};
use crate::{
    menus::{
        unitedit::{
            menuitems::{
                fileselect::{FileSelectMenuItem, NewFileMenuItem},
                skillselection::SkillMenuItem,
                weapon::WeaponAptMenuItem
            },
            UnitEditSequence
        }
    },
    uniteditdata::UnitEditData
};

#[unity::inject(namespace = "App", name = "UnitEditMenu", parent = BasicMenu)]
pub struct UnitEditMenu {
    pub unit: Unit,
    pub edit_data: UnitEditData,
    pub unit_edit: UnitEditSequence,
    pub menu_kind_v: i32,
    pub next_menu_kind_v: i32,
}
#[derive(Clone, PartialEq, Eq, Copy)]
pub enum UnitEditMenuKind {
    WeaponProfs,
    Skill,
    SkillSelection(i32),
    FileSelect,
    None,
}
impl UnitEditMenuKind {
    pub const SKILL_PAGE: i32 = 3;
    pub fn next_page(self, right: bool) -> Option<Self> {
        match self {
            UnitEditMenuKind::SkillSelection(v) => {
                let new = if right { v + 1 } else { v - 1 + Self::SKILL_PAGE } % Self::SKILL_PAGE;
                Some( UnitEditMenuKind::SkillSelection(new) )
            }
            _ => None,
        }
    }
}
impl UnitEditMenu {
    pub fn get_kind(self) -> UnitEditMenuKind {
        let v = self.menu_kind_v();
        match self.menu_kind_v() {
            0 => UnitEditMenuKind::WeaponProfs,
            1 => UnitEditMenuKind::Skill,
            2 => UnitEditMenuKind::FileSelect,
            _ => {
                if v < (UnitEditMenuKind::SKILL_PAGE + 3) { UnitEditMenuKind::SkillSelection(v - 3) }
                else { UnitEditMenuKind::None }
            }
        }
    }
    pub fn set_kind(self, kind: UnitEditMenuKind) {
        let v =
        match kind {
            UnitEditMenuKind::WeaponProfs => 0,
            UnitEditMenuKind::Skill => 1,
            UnitEditMenuKind::FileSelect => 2,
            UnitEditMenuKind::SkillSelection(v) => v + 3,
            UnitEditMenuKind::None => -1,
        };
        self.set_menu_kind_v(v);
    }
    pub fn new_file_menu(content: AccessoryShopChangeMenuContent) -> Self {
        let list = List_1::<BasicMenuItem>::new();
        let new_item = NewFileMenuItem::instantiate().unwrap();
        new_item.ctor();
        list.add(new_item);
        UnitEditData::get_file_list()
            .into_iter()
            .for_each(|file_path|{ list.add(FileSelectMenuItem::new(file_path).into()); });

        let menu = Self::instantiate().unwrap();
        menu.set_kind(UnitEditMenuKind::FileSelect);
        menu.ctor(list, content.into());
    }
    pub fn new(content: AccessoryShopChangeMenuContent, kind: UnitEditMenuKind, unit: Unit) -> Option<Self> {
        let list = List_1::<BasicMenuItem>::new();
        if let Some(data) = UnitEditData::get(unit.get_person()){
            match kind {
                UnitEditMenuKind::WeaponProfs => {
                    let apt = data.apt();
                    let sub_apt = data.sub_apt();
                    for i in 1..10 {
                        let active = if apt & (1 << i) != 0 { 2 } else if sub_apt & (1 << i) != 0 { 1 } else { 0 };
                        list.add(WeaponAptMenuItem::new(i, active).into())
                    }
                }
                UnitEditMenuKind::Skill => {
                    let skill_array = data.skill();
                    skill_array.m_list().iter().enumerate().for_each(|(i, m)| {
                        let m = m.clone().get_skill();
                        if m.index() != 0 { list.add(SkillMenuItem::new(m, i as i32).into()); }
                    });
                    list.add(SkillMenuItem::new(SkillData::get_2(0), -1).into());
                }
                _ => {}
            }
            if list.get_count() == 0 { None }
            else {
                let menu = Self::instantiate().unwrap();
                menu.set_edit_data(data);
                menu.ctor(list, content.into());
                Some(menu);
            }
        }
        else { None }

    }
    pub fn create_file_bind(unit_edit_sequence: ProcInst) {
        if let Some(root) = Self::get_root() {
            let content: AccessoryShopChangeMenuContent = unsafe { root.get_component_in_children(SystemType::from_il2cpp_type(AccessoryShopChangeMenuContent::class().raw().get_type()).unwrap(), true).cast() };
            if content.is_null() { return; }
            let equipment = root.get_component_in_children_3::<AccessoryEquipmentInfo>();
            let detail_box = root.get_component_in_children_3::<AccessoryDetailInfoWindow>();
            if !equipment.is_null() { Object_2::destroy_2(equipment.get_game_object()); }
            if !detail_box.is_null() { Object_2::destroy_2(detail_box.get_game_object()); }
            let menu = Self::new_file_menu(content);
            menu.create_bind(unit_edit_sequence, menu.create_default_desc(), "UnitEditMenuFileSelect");
        }
    }
    pub fn create_bind(proc: ProcInst, unit: Unit, kind: UnitEditMenuKind) {
        if let Some(root) = Self::get_root() {
            let content: AccessoryShopChangeMenuContent = unsafe { root.get_component_in_children(SystemType::from_il2cpp_type(AccessoryShopChangeMenuContent::class().raw().get_type()).unwrap(), true).cast() };
            if content.is_null() { return; }
            let equipment = root.get_component_in_children_3::<AccessoryEquipmentInfo>();
            let detail_box = root.get_component_in_children_3::<AccessoryDetailInfoWindow>();
            if let Some(menu) = Self::new(content, kind, unit){
                if !equipment.is_null() { equipment.close(); }
                if !detail_box.is_null() {}
                menu.create_bind(proc, menu.create_default_desc(), "UnitEditMenu");
            }
            else {}
        }
    }

    pub fn get_root() -> Option<AccessoryShopChangeRoot> {
        AccessoryShopChangeRoot::load_prefab_async();
        if AccessoryShopChangeRoot::is_loading_prefab() { return None; }
        let canvas = BasicMenuContent::get_canvas();
        let obj = ResourceManager_2::instantiate_2("UI/Hub/Shop/Prefabs/ShopAccChangeRoot", canvas.get_transform());
        if !obj.is_null() {
            let obj: AccessoryShopChangeRoot = obj.get_component_in_children_3();
            if !obj.is_null() { Some(obj) } else { None }
        }
        else { None }
    }
}

