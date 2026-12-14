use engage::app::{shopunitselectmenu::*, IBasicMenu, IBasicMenuMethods, IProcInstMethods, IShopUnitSelectMenuItemMethods, IShopUnitSelectRoot, IShopUnitSelectStatusMethods, IStructBase, UnitStatus};
use engage::system::Action;
use engage::unity_engine::IGameObjectMethods;
use outfit_core::*;
use unity::IlNull;
use crate::{
    menus::unitedit::menuitems::unitselect::UnitSelectMenuItem,
    menus::unitedit::UnitEditSequence,
    uniteditdata::UnitEditData
};

pub fn edit_outfit_menu_vtable() {
    if let Some(virtual_invoke) = CustomAssetMenu::class().raw_mut().get_virtual_method_mut("OnDispose") {
        virtual_invoke.method_ptr = custom_asset_menu_on_dispose as _;
    }
}

fn custom_asset_menu_on_dispose(menu: CustomAssetMenu, optional_method: OptionalMethod){
    if UnitAssetMenuData::is_unit_edit() {
        menu.unit_info_close();
        UnitEditData::get_list().iter().for_each(|u| {
            if let Some(assets) = UnitAssetMenuData::get_by_person_data(u.person().hash(), false){
                u.set_appearance_data_from_unit(assets);
            }
        });
        if let Some(shop_menu) = menu.get_super().try_cast::<ShopUnitSelectMenu>() {
            shop_menu.m_menu_content().get_game_object().set_active(true);
            let item = shop_menu.get_menu_item(shop_menu.m_select_index());
            if let Some(unit_select) = item.try_cast::<UnitSelectMenuItem>() {
                let unit = unit_select.get_unit();
                UnitInfo::set_unit(UnitInfo_Side::left(), unit, false, false, false, Action::null());
                if let Some(edit) = UnitEditData::get(unit.m_person()) {
                    if let Some(assets) = UnitAssetMenuData::get_by_person_data(unit.m_person().hash(), false){
                        edit.set_appearance_data_from_unit(assets);
                    }
                }
            }
            if let Some(unit_edit_proc) = shop_menu.get_super().try_cast::<UnitEditSequence>() {
                unit_edit_proc.shop_unit_select_root().m_shop_unit_select_status().open();
            }
            shop_menu.open_anime();
            IBasicMenu::set_m_suspend(shop_menu, 0);
        }
    }
    else { menu.on_dispose(); }
}