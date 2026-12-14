pub mod uniteditmenu;
pub mod editproc;
pub mod jobselection;
pub mod submenu;
pub mod menuitems;
pub mod appearance;
pub use crate::utils::register_class;
pub use crate::uniteditdata::*;
use crate::dvc::PersonPool;
use crate::menus::unitedit::jobselection::{UnitEditJobMenu, UnitEditJobSelectMenuItem};
use crate::utils::{il2str, to_opt};
use engage::{app::{
    assettable::prelude::IList_1Methods,
    procinst::*,
    basicmenuitem::*,
    classchangeroot::*,
    AccessoryShopChangeRoot, BackgroundManager, BasicMenuItem, BasicMenuItem_Attribute, BasicMenu_Result, GameUI, GameUI_Priority,
    IBasicMenuMethods, IShopUnitSelectMenu, IShopUnitSelectMenuContentMethods, IShopUnitSelectMenuItemMethods, IShopUnitSelectRoot, IStructData_1Methods,
    PersonData, Proc, ProcBoolMethod, ProcVoidMethod, ResourceManager_2, ShopTopMenuContent,
    ShopUnitSelectMenu, ShopUnitSelectMenuContent, ShopUnitSelectMenu_DecideEventHandler, ShopUnitSelectMenu_SelectEventHandler,
    ShopUnitSelectRoot, ShopUnitSelectStatus,
    UnitInfo, UnitPool, UnitUtil
}, prelude::List_1, system::Action_1, unity_engine::{GameObject, IGameObjectMethods, Object_2}, BasicMenuExt, ProcBoolMethodExt, ProcVoidMethodExt, TitleBar};
use engage::app::BasicMenu;
use unity::{Array, Cast, FromIlInstance, Il2CppString, IlNull, OptionalMethod};
use crate::menus::unitedit::menuitems::unitselect::UnitSelectMenuItem;
use crate::menus::unitedit::uniteditmenu::UnitEditMenu;

pub fn inject_unit_edit() {
    if cobapi::injection::register::<UnitEditSequence>().is_ok() { println!("UnitEditSequence is Injected"); }
    editproc::inject_edit_proc();
    menuitems::inject_menu_items();
    register_class::<UnitEditJobMenu>();
    register_class::<UnitEditJobSelectMenuItem>();
    appearance::edit_outfit_menu_vtable();
    // AccessoryMenuItemContent Edit
}

#[unity::inject(namespace="UnitEdit", name="UnitEditSequence", parent=ProcInst)]
pub struct UnitEditSequence {
    pub shop_unit_select_root: ShopUnitSelectRoot,
    pub file_path: Il2CppString,
    pub jump_to: i32,
    pub loaded: bool,
}

#[derive(Clone, Copy, Debug)]
#[repr(i32)]
pub enum UnitEditSequenceLabel {
    Load,
    Branch,
    CreateTopMenu,
    CreateFileSelect,
    CreateUnitSelectMenu,
    End,
}

impl UnitEditSequence {
    pub fn load_resources(_proc: UnitEditSequence, _optional_method: OptionalMethod) {
        AccessoryShopChangeRoot::load_prefab_async();
        ResourceManager_2::load_global_async::<GameObject>(UnitEditJobMenu::PREFAB_PATH.into(), Action_1::<GameObject>::null());
        ShopUnitSelectRoot::load_prefab_async();
        ShopTopMenuContent::load_prefab_async();
        UnitPool::reset();
        PersonPool::PIDS.iter().for_each(|&pid| {
            let pid = format!("PID_{}", pid);
            let person = PersonData::get(pid.into());
            UnitUtil::join_unit_2(person);
        });
    }
    pub fn create_bind(parent: ProcInst) {
        let edit = Self::instantiate().unwrap();
        IProcInstMethods::ctor(edit);
        let descs = [
            Proc::label(UnitEditSequenceLabel::Load as i32),
                Proc::call_2(ProcVoidMethod::from_fn(edit, Self::load_resources).unwrap()),
                Proc::wait_while_true_2(ProcBoolMethod::from_fn(edit, Self::is_loading_resources).unwrap()),
                Proc::jump(UnitEditSequenceLabel::CreateTopMenu as i32),

            Proc::label(UnitEditSequenceLabel::Branch as i32),
                Proc::call_2(ProcVoidMethod::from_fn(edit, Self::branch).unwrap()),

            Proc::label(UnitEditSequenceLabel::CreateTopMenu as i32),
                Proc::call_2(ProcVoidMethod::from_fn(edit, Self::create_top_menu).unwrap()),
                Proc::jump(UnitEditSequenceLabel::Branch as i32),

            Proc::label(UnitEditSequenceLabel::CreateFileSelect as i32),
                Proc::call_2(ProcVoidMethod::from_fn(edit, Self::create_file_select).unwrap()),
                Proc::jump(UnitEditSequenceLabel::Branch as i32),

            Proc::label(UnitEditSequenceLabel::CreateUnitSelectMenu as i32),
                Proc::call_2(ProcVoidMethod::from_fn(edit, Self::create_unit_select).unwrap()),
                Proc::call_2(ProcVoidMethod::from_fn(edit, Self::destroy_unit_select).unwrap()),
                Proc::jump(UnitEditSequenceLabel::CreateTopMenu as i32),

            Proc::label(UnitEditSequenceLabel::End as i32),
                Proc::call_2(ProcVoidMethod::from_fn(edit, Self::unload_resources).unwrap()),
                Proc::end(),
        ];
        edit.create_bind(parent, Array::from_slice(descs.as_ref()).unwrap(), "UnitEditSequence");
    }
    fn create_top_menu(proc: UnitEditSequence, _optional_method: OptionalMethod) {
        let list = List_1::<BasicMenuItem>::new();
        for i in 0..3 {
            let item = UnitEditTopMenuItem::instantiate().unwrap();
            IBasicMenuItemMethods::ctor(item);
            item.set_m_index(i);
            list.add(item.into());
        }
        let content = ShopTopMenuContent::create();
        let menu = BasicMenu::new(list, content.into());
        menu.create_bind(proc, menu.create_default_desc(), "UnitEditTopMenu");
        menu.set_show_row_num(3);
    }
    fn create_file_select(proc: UnitEditSequence, _optional_method: OptionalMethod) {
        UnitEditMenu::create_file_bind(proc.into());
    }
    fn destroy_unit_select(proc: UnitEditSequence, _optional_method: OptionalMethod){
        if !proc.shop_unit_select_root().is_null() { Object_2::destroy_2(proc.shop_unit_select_root()); }
    }
    pub fn branch(proc: UnitEditSequence, _optional_method: OptionalMethod) {
        match proc.jump_to() {
            2 => { proc.jump(UnitEditSequenceLabel::CreateTopMenu as i32);}
            3 => { proc.jump(UnitEditSequenceLabel::CreateFileSelect as i32); }
            4 => { proc.jump(UnitEditSequenceLabel::CreateUnitSelectMenu as i32); }
            _ => { proc.jump(UnitEditSequenceLabel::End as i32); }
        }
        proc.set_jump_to(0);
    }

    extern "C" fn is_loading_resources(_proc: UnitEditSequence, _optional_method: OptionalMethod) -> bool {
        AccessoryShopChangeRoot::is_loading_prefab() || ResourceManager_2::is_loading_2(UnitEditJobMenu::PREFAB_PATH.into())
            || ShopUnitSelectRoot::is_loading_prefab() || ShopTopMenuContent::is_loading_prefab()
    }
    pub fn unload_resources(proc: UnitEditSequence, _optional_method: OptionalMethod) {
        proc.save_data();
        AccessoryShopChangeRoot::unload_prefab();
        ResourceManager_2::release_global(UnitEditJobMenu::PREFAB_PATH.into());
        ShopUnitSelectRoot::unload_prefab();
        ShopTopMenuContent::unload_prefab();
        UnitPool::reset();
    }
    pub fn save_data(self){
        if let Some(filename) = il2str(self.file_path()).filter(|s| s.len() > 2 && s.is_ascii()){
            UnitEditData::save(filename.into());
        }
    }
    pub fn create_unit_select(proc: UnitEditSequence, _optional_method: OptionalMethod) {
        let canvas = GameUI::get_canvas(GameUI_Priority::default());
        let transform = canvas.get_transform();
        let x = ResourceManager_2::instantiate_2("UI/Hub/Shop/Prefabs/ShopUnitSelectRoot", transform);
        if !x.is_null() {
            let root = x.get_component::<ShopUnitSelectRoot>();
            if !root.is_null() {
                proc.set_shop_unit_select_root(root);
                TitleBar::open_header("Unit Edit Menu", "Select a unit to edit.", Il2CppString::null());
                if !BackgroundManager::is_bind() { BackgroundManager::bind_2(); }
                let game_object = root.m_shop_unit_select_menu_object();
                let menu_item_list = List_1::<BasicMenuItem>::new();
                let menu_content = game_object.get_component::<ShopUnitSelectMenuContent>();
                let max = IShopUnitSelectMenuContentMethods::get_menu_item_content_max(menu_content);
                let select = ShopUnitSelectMenu_SelectEventHandler::new(root.into(), ShopUnitSelectRoot::on_select_menu_item_method_info().into());
                let menu = ShopUnitSelectMenu::instantiate().unwrap();
                let decided = ShopUnitSelectMenu_DecideEventHandler::new(root.into(), ShopUnitSelectRoot::on_decide_menu_item_method_info().into());
                let mut count = 0;
                PersonPool::PIDS.iter().for_each(|&pid| {
                    let pid = format!("PID_{}", pid);
                    let person = PersonData::get(pid.into());
                    if let Some(unit) = to_opt(UnitPool::get_from_person(person, false)){
                        let item = UnitSelectMenuItem::instantiate().unwrap();
                        IShopUnitSelectMenuItemMethods::ctor(item, unit, decided, select);
                        menu_item_list.add(item.into());
                        count += 1;
                    }
                    else if let Some(unit) = to_opt(UnitUtil::join_unit_2(person)){
                        let item = UnitSelectMenuItem::instantiate().unwrap();
                        IShopUnitSelectMenuItemMethods::ctor(item, unit, decided, select);
                        menu_item_list.add(item.into());
                        count += 1;
                    }
                });
                if count > 0 {
                    menu.set_m_show_god_ring_icon(false);
                    menu.set_m_game_object(game_object);
                    let descs = menu.create_default_desc();
                    menu.create_bind(proc, descs, Il2CppString::null());
                    menu.set_show_row_num(max -1);
                    let status = root.m_unit_status_object().get_component::<ShopUnitSelectStatus>();
                    root.set_m_shop_unit_select_status(status);
                    unsafe { crate::menus::unitselect::open_status(status, None); }
                    UnitInfo::push_mode_model_only();
                    UnitInfo::set_visible(true);
                }
            }
        }
    }
}

#[unity::inject(namespace="UnitEdit", name="UnitEditTopMenuItem", parent=BasicMenuItem)]
pub struct UnitEditTopMenuItem {}

#[unity::injected_methods]
impl UnitEditTopMenuItem {
    #[override_virtual(name="ACall")]
    pub fn a_call(self) -> BasicMenu_Result {
        if self.is_attribute_disable() { BasicMenu_Result::se_miss() }
        else {
            let i = self.m_index();
            match i {
                0 => {
                    if let Some(edit_sequence) = self.m_menu().get_super().try_cast::<UnitEditSequence>() {
                        edit_sequence.set_jump_to(UnitEditSequenceLabel::CreateFileSelect as i32);
                    }
                    BasicMenu_Result::close_decide()
                }
                1 => {
                    if let Some(edit_sequence) = self.m_menu().get_super().try_cast::<UnitEditSequence>() {
                        edit_sequence.set_jump_to(UnitEditSequenceLabel::CreateUnitSelectMenu as i32);
                    }
                    BasicMenu_Result::close_decide()
                }
                2 => { BasicMenu_Result::pass() }
                _ => { BasicMenu_Result::pass() }
            }
        }
    }
    #[override_virtual(name="BCall")]
    fn b_call(self) -> BasicMenu_Result {
        if let Some(edit_sequence) = self.m_menu().get_super().try_cast::<UnitEditSequence>() {
            edit_sequence.set_jump_to(UnitEditSequenceLabel::End as i32);
        }
        BasicMenu_Result::close_cancel()
    }
    #[override_virtual(name="GetName")]
    pub fn get_name(self) -> Il2CppString {
        let i = self.m_index();
        match i {
            0 => "Load".into(),
            1 => "Edit Units".into(),
            2 => "Set Active".into(),
            _ => { "???".into() }
        }
    }
    #[override_virtual(name="BuildAttribute")]
    pub fn build_attribute(self) -> BasicMenuItem_Attribute {
        let i = self.m_index();
        match i {
            0 => BasicMenuItem_Attribute::enable(),
            1 => {
                if let Some(menu) = self.m_menu().get_super().try_cast::<UnitEditSequence>() {
                    if menu.loaded() { BasicMenuItem_Attribute::enable() }
                    else { BasicMenuItem_Attribute::hide() }
                }
                else { BasicMenuItem_Attribute::disable() }
            }
            2 => { BasicMenuItem_Attribute::disable() }
            _ => { BasicMenuItem_Attribute::hide() }
        }
    }
}

