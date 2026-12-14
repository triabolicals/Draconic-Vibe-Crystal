use engage::{app::accessorymenuitem::*, app::ISpriteAtlasManager_2, unity_engine::{
    IGameObjectMethods, ui::{IGraphicMethods, IImageMethods},
    recttransform::*
}, tm_pro::ITMP_TextMethods, system::collections::generic::IDictionary_2Methods, Mess, List_1Ext};
use engage::app::{BasicMenuItem, BasicMenuItem_Attribute, BasicMenu_Result, IBasicMenu, IBasicMenuItem, IBasicMenuItemMethods, IShopUnitSelectMenuItemMethods, ISkillDataMethods, IStructBase, IStructData_1Methods, ItemData, ItemData_Kinds, ShopUnitSelectRoot, SkillData, Unit, UnitInfo, UnitInfo_Side};
use engage::prelude::List_1;
use unity::{Cast, FromIlInstance, Il2CppString, IlNull};

#[unity::inject(
	namespace = "",
	name = "UnitEditMenu.WeaponAptMenuItem",
	parent= AccessoryMenuItem
)]
pub struct WeaponAptMenuItem {
    pub kind: i32,
    pub active: i32,
}

#[unity::injected_methods]
impl WeaponAptMenuItem {
    #[override_virtual(name="BuildAttribute")] fn build_attribute(self) -> BasicMenuItem_Attribute { BasicMenuItem_Attribute::enable() }
    #[override_virtual(name="ACall")]
    pub fn a_call(self) -> BasicMenu_Result {
        let active = self.active();
        let new = active + 1 % 3;
        self.set_active(new);
        BasicMenu_Result::se_cursor()
    }
    #[override_virtual(name="BCall")]
    pub fn b_call(self) -> BasicMenu_Result {
        if let Some(menu) = self.m_menu().try_cast::<crate::menus::unitedit::uniteditmenu::UnitEditMenu>() {
            let edit_data = menu.edit_data();
            let mut apt = 0;
            let mut sub_apt = 0;
            menu.m_full_menu_item_list().iter().filter_map(|i| i.try_cast::<WeaponAptMenuItem>())
                .for_each(|i|{
                    if i.active() == 1 { sub_apt |= 1 << i.kind(); }
                    else if i.active() == 2 { apt |= 1 << i.kind(); }
                });
            edit_data.set_apt(apt);
            edit_data.set_sub_apt(sub_apt);
        }
        BasicMenu_Result::close_cancel()
    }
    #[override_virtual(name="GetName")]
    pub fn get_name(self) -> Il2CppString { ItemData::get_kind_name(ItemData_Kinds{ value: self.kind() }) }
    #[override_virtual(name="OnSelect")]
    pub fn on_select(self) {

    }
}
impl WeaponAptMenuItem {
    pub fn new(kind: i32, active: i32) -> Self {
        let item = Self::instantiate().unwrap();
        item.set_kind(kind);
        item.set_active(active);
        item
    }
}