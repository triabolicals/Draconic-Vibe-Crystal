use engage::{
	app::accessorymenuitem::*,
	List_1Ext,
	app::{BasicMenuItem_Attribute, BasicMenu_Result, GameMessage, IBasicMenu, IBasicMenuItem, IBasicMenuItemMethods, IBasicMenuMethods, IProcInstMethods, IShopUnitSelectMenuItemMethods, SoftwareKeyboard, SoftwareKeyboard_Preset},
	system::Action_1
};
use unity::{Cast, FromIlInstance, Il2CppString, IlNull, OptionalMethod};
use crate::{
	menus::{unitedit::{uniteditmenu::UnitEditMenu, UnitEditSequenceLabel}},
	uniteditdata::UnitEditData,
	utils::il2str
};

#[unity::inject(namespace = "", name = "UnitEditMenu.FileSelectMenuItem",parent= AccessoryMenuItem)]
pub struct FileSelectMenuItem { pub filename: Il2CppString, }

#[unity::inject(namespace = "",name = "UnitEditMenu.NewFileMenuItem",parent= AccessoryMenuItem)]
pub struct NewFileMenuItem {}

#[unity::injected_methods]
impl FileSelectMenuItem {
	#[override_virtual(name="ACall")]
	pub fn a_call(self) -> BasicMenu_Result {
		if let Some(edit_menu) = self.m_menu().try_cast::<UnitEditMenu>() {
			let edit_sequence = edit_menu.unit_edit();
			if let Some(prev_filename) = il2str(edit_menu.unit_edit().file_path()).filter(|n| n.len() > 2){ UnitEditData::save(prev_filename.into()); }
			edit_sequence.set_file_path(self.filename());
			UnitEditData::load(self.filename());
			edit_sequence.set_jump_to(UnitEditSequenceLabel::CreateUnitSelectMenu as i32);
			edit_menu.close();
		}
		BasicMenu_Result::close_decide()
	}
	#[override_virtual(name="BCall")] fn b_call(self) -> BasicMenu_Result { BasicMenu_Result::close_cancel() }
	#[override_virtual(name="BuildAttribute")] pub fn build_attribute(self) -> BasicMenuItem_Attribute { BasicMenuItem_Attribute::enable() }
}
impl FileSelectMenuItem {
	pub fn new(f: impl Into<Il2CppString>) -> Self {
		let item = Self::instantiate().unwrap();
		IBasicMenuItemMethods::ctor(item);
		item.set_filename(f.into());
		item
	}
}

#[unity::injected_methods]
impl NewFileMenuItem {
	#[override_virtual(name = "ACall")]
	pub fn a_call(self) -> BasicMenu_Result {
		let call_back = Action_1::<Il2CppString>::new(self.into(), enter_new_file_name_method_info().into());
		SoftwareKeyboard::create_bind(
			self.m_menu(), 
			16, 
			"".into(), 
			"Enter a name for the new file.", 
			"", 
			SoftwareKeyboard_Preset::default(), 
			call_back
		);
		BasicMenu_Result::se_cursor()
	}
	#[override_virtual(name = "BCall")] fn b_call(self) -> BasicMenu_Result { BasicMenu_Result::close_cancel() }
	#[override_virtual(name = "BuildAttribute")] fn build_attribute(self) -> BasicMenuItem_Attribute { BasicMenuItem_Attribute::enable() }
	#[override_virtual(name = "GetName")] fn get_name(self) -> Il2CppString { "New".into() }
}

#[unity::callback]
fn enter_new_file_name(item: NewFileMenuItem, filename: Il2CppString, method_info: OptionalMethod) {
	if filename.is_null() || filename.is_empty() { return; }
	let mut list = vec![];
	item.get_menu().m_full_menu_item_list().iter().for_each(|item| {
		if let Some(file) = item.try_cast::<FileSelectMenuItem>() {
			if let Some(name) = il2str(file.filename()) { list.push(name); }
		}
	});
	if let Some(edit_menu) = item.m_menu().try_cast::<UnitEditMenu>() {
		if let Some(new_filename) = il2str(filename){
			if !new_filename.is_ascii() || new_filename.len() < 2 { GameMessage::create_key_wait(edit_menu, format!("'{}' is not a valid filename", new_filename)); }
			else if list.contains(&new_filename) { GameMessage::create_key_wait(edit_menu, format!("'{}' already exists.", new_filename)); }
			else {
				if let Some(prev_filename) = il2str(edit_menu.unit_edit().file_path()).filter(|n| n.len() > 2){ UnitEditData::save(prev_filename.into()); }
				UnitEditData::reset_all();
				let edit_sequence = edit_menu.unit_edit();
				edit_sequence.set_file_path(new_filename.into());
				edit_sequence.set_jump_to(UnitEditSequenceLabel::CreateUnitSelectMenu as i32);
				edit_menu.close();
			}
		}
	}
}
