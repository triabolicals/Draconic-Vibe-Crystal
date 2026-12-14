use engage::{app::{
    unit::*, unitinfo::*,
    procinst::*,
    shopunitselectmenuitem::*, shopunitselectmenu::*, shopunitselectroot::*,
}, system::IDelegate, app::{BasicMenu_Result, IBasicMenuItem, IShopUnitSelectStatusMethods}, system::Action, BasicMenuExt};
use engage::app::assettable::prelude::IList_1Methods;
use engage::prelude::List_1;
use unity::{Cast, FromIlInstance, Il2CppString, IlNull};
use super::*;
use crate::menus::unitedit::menuitems::submenu::UnitSubMenuItem;

#[unity::inject(namespace="", name="UnitEditMenu.UnitSelectMenuItem", parent=ShopUnitSelectMenuItem)]
pub struct UnitSelectMenuItem  {}

#[unity::injected_methods]
impl UnitSelectMenuItem {
    #[override_virtual(name="ACall")]
    pub fn a_call(self) -> BasicMenu_Result {
        let list = List_1::<BasicMenuItem>::new();
        for i in 0..6 {
            let item = UnitSubMenuItem::instantiate().unwrap();
            IBasicMenuItemMethods::ctor(item);
            item.set_unit(self.get_unit());
            item.set_m_index(i);
            list.add(item.into());
        }
        let menu_content = BasicMenuContent::create();
        let menu = BasicMenu::new(list, menu_content);
        menu.create_bind(self.m_menu(), menu.create_default_desc(), Il2CppString::null());
        menu.bind_parent_menu();
        menu.set_transform_as_sub_menu(self.m_menu(), self);
        menu.set_show_row_num(list.get_count());
        BasicMenu_Result::se_cursor()
    }
    #[override_virtual(name="BCall")]
    pub fn b_call(self) -> BasicMenu_Result {
        if !self.m_decide_event_handler().is_null() {
            if let Some(root) = self.m_decide_event_handler().m_target().try_cast::<ShopUnitSelectRoot>() {
                root.m_shop_unit_select_status().close();
            }
        }
        UnitInfo::set_unit(UnitInfo_Side::left(), Unit::null(), false, true, true, Action::null());
        BasicMenu_Result::close_cancel()
    }
    #[override_virtual(name="GetName")]
    pub fn get_name(self) -> Il2CppString { "Recruit Units".into() }
}
