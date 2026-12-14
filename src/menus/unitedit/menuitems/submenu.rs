use engage::{
	app::{IProcInstMethods, IShopUnitSelectRoot, IShopUnitSelectStatusMethods, ShopUnitSelectMenu, Unit},
	app::unitselectsubmenu::*,
	unity_engine::gameobject::*,
	unity_engine::IComponentMethods
};
use outfit_core::CustomAssetMenu;
use unity::{Cast, Il2CppString};
use crate::{
	menus::{
		unitedit::{
			editproc::UnitEditProc, jobselection::UnitEditJobMenu,
			uniteditmenu::{UnitEditMenu, UnitEditMenuKind},
			UnitEditSequence
		}
	}
};
use super::*;

#[unity::inject(
	namespace = "",
	name = "UnitEditMenu.SubMenuItem",
	parent=UnitSelectSubMenu_BaseMenuItem
)]
pub struct UnitSubMenuItem {
	pub unit: Unit,
}
#[unity::injected_methods]
impl UnitSubMenuItem {
	#[override_virtual(name="GetName")]
	pub fn get_name(self) -> Il2CppString {
		match self.m_index() {
			0 => "Set Name".into(),
			1 => "Set Class".into(),
			2 => "Stats/Growths/Caps".into(),
			3 => "Personal Skills".into(),
			4 => "Proficiencies".into(),
			5 => "Appearance".into(),
			_ => "???".into(),
		}
	}
	#[override_virtual(name="ACall")]
	pub fn a_call(self) -> BasicMenu_Result {
		let proc = self.m_menu().get_super();
		let unit = self.unit();
		if let Some(shop_menu) = proc.try_cast::<ShopUnitSelectMenu>(){
			let index = 1 << self.m_index();
			if index & 58 != 0 {
				if let Some(edit_sequence) = shop_menu.try_cast::<UnitEditSequence>() {
					edit_sequence.shop_unit_select_root().m_shop_unit_select_status().close();
				}
			}
			match self.m_index() {
				0 => { BasicMenu_Result::close_decide() }
				1 => {
					UnitEditJobMenu::create_bind(proc, unit);
					BasicMenu_Result::close_decide()
				}
				2 => {
					UnitEditProc::create_bind(proc, unit);
					BasicMenu_Result::close_decide()
				}
				3 => {
					UnitEditMenu::create_bind(proc, unit, UnitEditMenuKind::Skill);
					BasicMenu_Result::close_decide()
				}
				4 => {
					UnitEditMenu::create_bind(proc, unit, UnitEditMenuKind::WeaponProfs);
					BasicMenu_Result::close_decide()
				}
				5 => {
					CustomAssetMenu::create_bind_unit_info(proc, unit);
					shop_menu.m_menu_content().get_game_object().set_active(false);
					BasicMenu_Result::close_decide()
				}
				_ => BasicMenu_Result::pass(),
			}
		}
		else { BasicMenu_Result::pass() }
	}
	#[override_virtual(name="BCall")]
	pub fn b_call(self) -> BasicMenu_Result { BasicMenu_Result::close_cancel() }
}