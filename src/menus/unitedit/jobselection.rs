use engage::{
	app::{classchangejobmenu::*, BasicMenuContent, BasicMenuItem, BasicMenuItem_Attribute, BasicMenu_Result, BattleInfo_Flags, ClassChange, ClassChangeRoot, ClassChange_ChangeJobData, IBasicMenu, IBasicMenuContentMethods, IBasicMenuItem, IBasicMenuItemMethods, IBasicMenuMethods, IBitField32, IClassChangeRoot, IClassChangeRootMethods, IClassChange_ChangeJobDataMethods, IHelpProc, IJobDataMethods, IPersonDataMethods, IProcInstMethods, IStructBase, IUnit, IUnitEnhanceFactorsMethods, IUnitMethods, IUnitStatusSetterMethods, JobData, ProcInst, ResourceManager_2, Unit},
	List_1Ext,
	prelude::List_1,
	system::collections::generic::IList_1Methods,
	unity_engine::{IBehaviourMethods, IGameObjectMethods}
};
use unity::{Cast, FromIlInstance, Il2CppString, IlNull};
use crate::menus::unitedit::editproc::UnitEditProc;
use crate::uniteditdata::UnitEditData;

#[unity::inject(
	namespace = "UnitEdit",
	name = "JobMenu",
	parent= ClassChangeJobMenu
)]
pub struct UnitEditJobMenu {
	pub unit: Unit,
	pub cc_copy: Unit,
	pub edit: UnitEditData,
}

#[unity::inject(
	namespace = "UnitEdit",
	name = "JobMenuItem",
	parent= ClassChangeJobMenu_ClassChangeJobMenuItem
)]
pub struct UnitEditJobSelectMenuItem {}

#[unity::injected_methods]
impl UnitEditJobMenu {
	#[override_virtual(name="OnDispose")]
	fn on_dispose(self) {
		if let Some(edit_proc) = self.get_super().try_cast::<UnitEditProc>() {
			edit_proc.m_help_manager().set_enabled(true);
			edit_proc.update_unit_status();
		}
	}
}
impl UnitEditJobMenu {
	pub const PREFAB_PATH: &'static str = "UI/Sortie/ClassChange/Prefabs/JobSelectRoot";
	pub fn get_menu_items(unit: Unit) -> List_1::<BasicMenuItem> {
		let cc_list = ClassChange::get_job_list_all();
		let list = List_1::<BasicMenuItem>::new();
		cc_list.iter().for_each(|cc_data|{
			let attr = UnitEditJobSelectMenuItem::get_attribute(cc_data, unit);
			if attr.value <= 2 {
				cc_data.set_is_enough_level(true);
				cc_data.set_is_enough_item(true);
				let item = UnitEditJobSelectMenuItem::new(cc_data);
				item.set_attribute(attr);
				unsafe { list.add(item.cast()) }
			}
		});
		list
	}
	pub fn update_after(self, change_data: ClassChange_ChangeJobData){
		let job = change_data.get_job();
		let person = self.unit().get_person();
		let person_level = person.get_level() as i32;
		let level = if job.get_max_level() == 40 {
			if person.get_job().is_high() { person_level + 20 }
			else { person_level }
		}
		else if person_level > 20 { person_level - 20 }
		else if job.is_high() { person_level + 20 }
		else { person_level };

		let cc = self.cc_copy();
		cc.set_level(level);
		cc.set_job(change_data.get_job());
		cc.m_selected_weapon_mask().set_m_value(change_data.get_job_weapon_mask().m_value());
		cc.item_put_off_all();
		self.m_root().m_unit_info_after().set_data(cc, BattleInfo_Flags{value: 0});
	}
	pub fn create_bind(proc: ProcInst, unit: Unit) {
		let canvas = BasicMenuContent::get_canvas();
		let obj = ResourceManager_2::instantiate("UI/Sortie/ClassChange/Prefabs/JobSelectRoot", canvas);
		if !obj.is_null() {
			let root = obj.get_component::<ClassChangeRoot>();
			let items = UnitEditJobMenu::get_menu_items(unit);
			if items.get_count() == 0 { return; }
			if let Some(data) = UnitEditData::get(unit.get_person()){
				root.init_unit_info_all();
				let menu = Self::instantiate().unwrap();
				menu.ctor(items);
				menu.set_edit(data);
				menu.set_unit(unit);
				menu.set_m_root(root);
				root.set_unit_info_before(unit);
				let copy = Unit::new(true);
				copy.clear();
				copy.copy_from(unit);
				copy.set_force(unit.m_force());
				copy.clear_god_unit_from_copy();
				copy.clear_ring();
				copy.get_enhance_factors().clear_food_values();
				copy.get_enhance_factors().clear_hub();
				copy.get_enhance_factors().clear_item_value();
				copy.update_state();
				menu.set_cc_copy(copy);
				let row = root.m_menu_content().get_menu_item_content_max();
				menu.set_m_show_row_num(row - 1);
				let descs = menu.create_default_desc();
				IProcInstMethods::create(menu, proc, descs, Il2CppString::null());
				menu.update_after(items.get(0));
			}

		}
	}
}

#[unity::injected_methods]
impl UnitEditJobSelectMenuItem {
	#[override_virtual(name="BuildAttribute")]
	fn build_attribute(self) -> BasicMenuItem_Attribute { self.m_attribute() }
	#[override_virtual(name="CustomCall")] fn custom_call(self) -> BasicMenu_Result { BasicMenu_Result::pass() }
	#[override_virtual(name="OnSelect")]
	pub fn on_select(self) {
		if let Some(menu) = self.m_menu().try_cast::<UnitEditJobMenu>() {
			let original_unit = menu.unit();
			outfit_core::update_class_change_person(original_unit, self.m_job_data().get_job());
			menu.update_after(self.m_job_data());
		}
    }
	#[override_virtual(name="ACall")]
	fn a_call(self) -> BasicMenu_Result {
		if !self.is_attribute_disable() {
			let unit = self.get_unit(false);
			unit.set_job(self.m_job_data().get_job());
			if let Some(menu) = self.m_menu().try_cast::<UnitEditJobMenu>() { menu.edit().set_job(self.m_job_data().get_job()); }
			unit.m_selected_weapon_mask().set_m_value(self.m_job_data().get_job_weapon_mask().m_value());
			BasicMenu_Result::close_decide()
		}
		else { BasicMenu_Result::se_miss() }
	}
}
impl UnitEditJobSelectMenuItem {
	pub fn get_attribute(job: ClassChange_ChangeJobData, unit: Unit) -> BasicMenuItem_Attribute {
		let job_data = job.get_job();
		let dress_gender = unit.get_dress_gender().value;
		let flag = job_data.get_flag().m_value();
		if flag & 4 != 0 && dress_gender == 1 || flag & 16 != 0 && dress_gender == 2 || job_data.get_weapon_mask_2().m_value() == 512 {
			BasicMenuItem_Attribute::hide()
		}
		else if unit.get_job().hash() == job.get_job().hash() {
			let selected = unit.m_selected_weapon_mask().m_value();
			let job_selected = job.get_job_weapon_mask().m_value();
			if selected & job_selected == job_selected { BasicMenuItem_Attribute::enable() }
			else { BasicMenuItem_Attribute::disable() }
		}
		else { BasicMenuItem_Attribute::enable() }
	}
	pub fn get_unit(self, unit_copy: bool) -> Unit {
		if let Some(menu) = self.m_menu().try_cast::<UnitEditJobMenu>() {
			let original_unit = menu.unit();
			if !unit_copy { original_unit } else {
				let copy = Unit::new(true);
				outfit_core::update_class_change_person(copy, self.m_job_data().get_job());
				copy.clear();
				copy.copy_from(original_unit);
				copy.set_force(original_unit.m_force());
				copy.clear_god_unit_from_copy();
				copy.clear_ring();
				copy.get_enhance_factors().clear_food_values();
				copy.get_enhance_factors().clear_hub();
				copy.get_enhance_factors().clear_item_value();
				copy.update_state();
				copy
			}
		}
		else { Unit::null() }
	}
	pub fn new(data: ClassChange_ChangeJobData) -> Self {
		let item = Self::instantiate().unwrap();
		item.ctor(data);
		item
	}
}