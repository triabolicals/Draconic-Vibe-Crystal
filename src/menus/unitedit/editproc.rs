use outfit_core::IComponentMethods;
use engage::{unity_engine::ITransformMethods, app::{
    helpproc::*, procinst::*, helpitemcapability::*, helpmanager::*,
    Capability, CapabilitySbyte, HelpItemCapability, HelpItemCharaName,
    ICapabilityBase_1Methods, IHelpManager, IJobDataMethods, IUnitMethods,
    IUnitStatusSetter, IUnitStatusSetter_CapabilityValueParam, IUnitStatusSetter_ValueParam,
    Pad, SkillArray, Unit, UnitStatus, UnitStatusSetter, UnitUtil
}, List_1Ext, Mess, combat::Kaneko, nn::hid::NpadButton, tm_pro::{ITMP_TextMethods, TextMeshProUGUI}, unity_engine::IGameObjectMethods, ProcVoidMethodExt};
use engage::app::{GameSound, HelpManager_Item, HelpParamSetter, IHelpParamSetterMethods, IPersonDataMethods, IUnit, Mess_IconCategory, Proc, ProcDesc, ProcVoidMethod, UnitInfo, UnitInfo_Side};
use engage::combat::Character;
use engage::unity_engine::rendering::coreunsafeutils::ICoreUnsafeUtils_DefaultKeyGetter_1Methods;
use unity::{Array, Cast, ClassIdentity, FromIlInstance, Il2CppString, IlNull, OptionalMethod};
use crate::dvc::unitstatus::set_param_value;
use crate::uniteditdata::UnitEditData;
use crate::utils::{register_class, to_opt};

pub fn inject_edit_proc() {
    register_class::<UnitEditProc>();
    register_class::<EditProcCapability>();
}


#[unity::inject(namespace="", name="UnitEditProc", parent=HelpProc)]
pub struct UnitEditProc {
    pub unit: Unit,
    pub edit_data: UnitEditData,
    pub capability_mode: i32,
}
#[unity::inject(namespace="", name="UnitEdit.EditProcCapability", parent=HelpItemCapability)]
pub struct EditProcCapability {}

#[unity::injected_methods]
impl EditProcCapability {
    #[override_virtual(name="SetContents")]
    pub fn set_contents2(self, setter: HelpParamSetter) {
        let unit = UnitInfo::get_unit(UnitInfo_Side::left());
        let mode = unit.get_fortune_seed();
        if mode <= 0 || mode > 3 || self.m_type().value >= 11 { self.set_contents(setter); }
        else {
            let frame = self.get_game_object();
            let original_value =
                if mode == 1 { unit.get_person().get_offset_n().get(self.m_type().value) as i32 }
                else if mode == 2 { unit.get_person().get_grow().get(self.m_type().value) as i32 }
                else if mode == 3 { unit.get_person().get_limit().get(self.m_type().value) as i32 }
                else { 0 };
            let text =
                format!("Original Value: {}\nAdjust {}/{}", original_value,
                        engage::app::Mess::create_sprite_tag(Mess_IconCategory::system(), "Plus"),
                        engage::app::Mess::create_sprite_tag(Mess_IconCategory::system(), "Minus"),
                );
            setter.set_fixed_text(frame, text.into());
        }
    }
}

impl UnitEditProc {
    pub fn create_bind(proc: ProcInst, unit: Unit){
        unit.set_m_fortune_seed(0);
        let edit = Self::instantiate().unwrap();
        IProcInstMethods::ctor(edit);
        if let Some(data) = UnitEditData::get(unit.m_person()) {
            edit.set_edit_data(data);
            edit.set_capability_mode(0);
            let descs = [
                Proc::r#yield(),
                Proc::call_2(ProcVoidMethod::from_fn(edit, Self::begin_proc).unwrap()),
                Proc::r#yield(),
                Proc::tick_2(ProcVoidMethod::from_fn(edit, Self::tick_proc).unwrap()),
                Proc::call_2(ProcVoidMethod::from_fn(edit, Self::end_proc).unwrap()),
                Proc::end()
            ];
            edit.create_bind(proc, Array::from_slice(&descs).unwrap(), Il2CppString::null());
        }
    }
    pub extern "C" fn begin_proc(this: UnitEditProc, optional_method: OptionalMethod) {
        this.begin();
        if this.is_dead() { return; }
        let manager = this.m_help_manager();
        manager.m_item_list().iter().for_each(|h| {
            if let Some(cap) = h.try_cast::<HelpItemCapability>() {
                cap.rebind_class(EditProcCapability::class());
            }
        })
    }
    pub fn get_current_item(self) -> HelpManager_Item { self.m_help_manager().m_item_list().get(self.m_help_manager().m_current_index()) }
    pub extern "C" fn tick_proc(this: UnitEditProc, optional_method: OptionalMethod) {
        if Pad::is_trigger(NpadButton::l()) {
            let v = (this.capability_mode() + 5) % 4;
            let unit = UnitInfo::get_unit(UnitInfo_Side::left());
            unit.set_m_fortune_seed(v as u32);
            this.set_capability_mode(v);
            this.update_unit_status();
            GameSound::post_event("Decide", Character::null());
            if this.get_current_item().try_cast::<HelpItemCapability>().is_some(){ this.m_help_manager().set_contents(false); }
            return;
        }
        else if Pad::is_trigger(NpadButton::r()) {
            let v = (this.capability_mode() + 1) % 4;
            let unit = UnitInfo::get_unit(UnitInfo_Side::left());
            unit.set_m_fortune_seed(v as u32);
            this.set_capability_mode(v);
            this.update_unit_status();
            GameSound::post_event("Decide", Character::null());
            if this.get_current_item().try_cast::<HelpItemCapability>().is_some(){ this.m_help_manager().set_contents(false); }
            return;
        }
        else if Pad::is_button(NpadButton::plus()) || Pad::is_button(NpadButton::minus()){
            if let Some(cap) = this.get_current_item().try_cast::<HelpItemCapability>(){
                let increase = Pad::is_button(NpadButton::plus());
                let se = if this.increment_unit_capability(cap.m_type().value, increase) { "Select" } else { "Ng" };
                GameSound::post_event(se.into(), Character::null());
                return;
            }
        }
        this.tick();
    }
    pub extern "C" fn end_proc(this: UnitEditProc, _optional_method: OptionalMethod) {
        this.unit().set_m_fortune_seed(0);
        this.set_capability_mode(0);
        this.update_unit_status();
        this.end();
    }
    pub fn increment_unit_capability(self, capability_type: i32, increase: bool) -> bool {
        let edit = self.edit_data();
        match self.capability_mode() {
            2 => {
                let v = edit.grow().get(capability_type) as i32;
                let new = v + if increase { 5 } else { -5 };
                if new < 0 || new > 125 { return false; }
                edit.grow().set(capability_type, new as u8);
            }
            3 => {
                let v = edit.limit().get(capability_type);
                let new = v + if increase { 1 } else { -1 };
                if new < -10 || new > 10 { return false; }
                edit.limit().set(capability_type, new);
            }
            1 => {
                let v = edit.offset().get(capability_type);
                let new = v + if increase { 1 } else { -1 };
                if new < -10 || new > 10 { return false; }
                edit.offset().set(capability_type, new);
            }
            _ => {}
        }
        self.update_unit_status();
        true
    }
    pub fn update_unit_status(self) {
        let setter = UnitStatus::get_game_object().get_component::<UnitStatusSetter>();
        let param_root = setter.get_transform();
        if let Some(parameter) = to_opt(Kaneko::find_in_children(param_root, "Parameter2")){
            let text = parameter.get_child(0).get_game_object().get_component_in_children_3::<TextMeshProUGUI>();
            if !text.is_null(){
                match self.capability_mode() {
                    1 => { text.set_text_2("Base Offset".into(), true); }
                    2 => { text.set_text_2(Mess::get("MID_GAMESTART_GROWMODE_SELECT_TITLE"), true); }
                    3 => { text.set_text_2("Cap Modifiers".into(), true); }
                    _ => { text.set_text_2(Mess::get("MID_SYS_Capability"), true); }
                }
            }
        }
        let edit = self.edit_data();
        match self.capability_mode() {
            1 => {
                let mut total = 0;
                setter.m_capability().iter().for_each(|v| {
                    let cap_index = v.m_capability_type().value;
                    let grow_t = edit.offset().get(cap_index) as i32;
                    set_param_value(v.into(), grow_t, 0, false);
                    total += grow_t;
                });
                set_param_value(setter.m_rating(), total, 0, false);
            }
            2 => {
                let mut total = 0;
                setter.m_capability().iter().for_each(|v| {
                    let cap_index = v.m_capability_type().value;
                    let grow_t = edit.grow().get(cap_index) as i32;
                    set_param_value(v.into(), grow_t, 0, false);
                    total += grow_t;
                });
                set_param_value(setter.m_rating(), total, 0, false);
            }
            3 => {
                let mut total = 0;
                let mut total_other = 0;
                let limit = edit.limit();
                setter.m_capability().iter().for_each(|v| {
                    let cap_index = v.m_capability_type().value;
                    let limit = limit.get(cap_index) as i32;
                    set_param_value(v.into(), limit, 0, false);
                    total_other += limit;
                });
                set_param_value(setter.m_rating(), total, total_other, false);
            }
            _ => {
                let level = if self.unit().get_job().is_high() { 20 } else { 0 } + edit.level() - 1;
                let unit = self.unit();
                let job = unit.get_job();
                let mut stats = [0i32; 11];
                for i in 0..10 {
                    let stat = UnitUtil::get_round_grow(level * (edit.grow().get(i) as i32)) + edit.offset().get(i) as i32 + job.get_base().get(i) as i32;
                    if stat < 0 { stats[i as usize] = (i == 0) as i32; } else { stats[i as usize] = stat; }
                }
                let mut total = 0;
                setter.m_capability().iter().for_each(|v| {
                    let cap_index = v.m_capability_type().value;
                    set_param_value(v.into(), stats[cap_index as usize], 0, false);
                    if cap_index != 0 { total += stats[cap_index as usize]; }
                });
                set_param_value(setter.m_rating(), total, 0, false);
                setter.m_capability().iter().for_each(|v| { crate::dvc::unitstatus::set_plus_minus_status_up(v.m_god_up_balloon(), true); });
                crate::dvc::unitstatus::set_plus_minus_status_up(setter.m_rating().m_god_up_balloon(), true);
            }
        }
    }
}