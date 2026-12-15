use engage::{
    system::collections::generic::IList_1Methods,
    app::{
        IStructDataArray_1Methods, IStructBase,
        ICapabilityBase_1Methods, IJobDataMethods, IPersonDataMethods,
        GameSound, Pad, BattleInfo_Flags,
        unit::*, unitstatus::*, unitstatussetter::*, keyhelpdata::*,
    },
    unity_engine::{animator::*, gameobject::*, component::*},
    List_1Ext,
    Mess,
    combat::{Character, Kaneko},
    nn::hid::NpadButton,
    tm_pro::{ITMP_TextMethods, TextMeshProUGUI},
    unity_engine::ITransformMethods,
};
use engage::app::{CapabilityDefinition, HelpItemBattleInfo, HelpItemCapability, HelpParamSetter, IHelpItemBattleInfo, IHelpItemCapability, IHelpParamSetterMethods, ISkillArray, ISkillDataMethods, UnitInfo, UnitInfo_Side};
use unity::{il2cpp::Il2CppClass, Cast, Class, IlNull, OptionalMethod};
use crate::utils::{override_vtable, to_opt};

pub fn add_unit_status_key_help_data() {
    [("KHID_クラスチェンジ", 2)].into_iter().for_each(|(khid, button)|{
        if let Some(key) = to_opt(KeyHelpData::get(khid.into())){
            if !key.base().base().iter().any(|v| v.get_button_index() == button) {
                let x_key = KeyHelpData::new();
                x_key.set_button_index(button);
                x_key.set_mid("MID_CONFIG_OVERALLINFORMATION_TOGGLE");
                key.add(x_key);
            }
        }
    });
}
// Structure for lambda 'UnitStatusSetter.<>c__DisplayClass74_0'
#[repr(C)]
pub struct UnitStatusSetter74 {
    pub klass: &'static Il2CppClass,
    monitor: *const u8,
    pub status_setter: UnitStatusSetter,
    pub unit: Unit,
}

fn set_data(this: &mut UnitStatusSetter74, _f: i64, _: OptionalMethod) {
    this.status_setter.set_data_impl(this.unit);
    adjust_titles(this.status_setter, 0, false);
}

pub fn unit_status_tick_method_edit() {
    if let Some(class) = Class::try_lookup("App", "UnitStatusSetter.<>c__DisplayClass74_0").ok()
        .map(|v| v.raw_mut())
    {
        if let Some(method) = class.get_method_from_name("<SetData>b__0", 1) { method.method_ptr = set_data as _; }
        else { println!("Cannot Find <SetData>b__0"); }
    }
    else { println!("Cannot Find UnitStatusSetter.<>c__DisplayClass74_0"); }
    if let Some(method) = Class::lookup("App", "UnitStatus").raw_mut().get_method_from_name("Tick", 0) {
        method.method_ptr = unit_status_tick as _;
    }
    override_vtable("App", "HelpItemCapability", "SetContents", help_capability_set_contents as _);
    override_vtable("App", "HelpItemBattleInfo", "SetContents", help_battle_info_set_contents as _);
}
pub fn toggle_parameter_change(setter: UnitStatusSetter, unit: Unit, increase: bool) {
    let v = get_unit_status_mode(setter);
    let new = (if increase { v + 1 } else { v + 2 }) % 3;
    change_parameter_mode(setter, unit, new, false);
}
fn adjust_titles(setter: UnitStatusSetter, state: u8, job: bool){
    let param_root = setter.get_transform();
    if let Some(parameter) = to_opt(Kaneko::find_in_children(param_root, "Parameter2")){
        let text = parameter.get_child(0).get_game_object().get_component_in_children_3::<TextMeshProUGUI>();
        if !text.is_null(){
            match state {
                1 => {
                    let mid = if job { "MID_SORTIE_SKILL_CATEGORY_JOB" } else { "MID_SORTIE_SKILL_CATEGORY_PERSON"};
                    text.set_text_2(format!("{} ({})", Mess::get("MID_GAMESTART_GROWMODE_SELECT_TITLE"), Mess::get(mid)), true);
                }
                2 => {
                    text.set_text_2(format!("{} ({})", Mess::get("MID_SYS_Capability"), Mess::get("MID_SYS_MAX")), true);
                }
                _ => { text.set_text_2(Mess::get("MID_SYS_Capability"), true); }
            }
        }
    }
    if let Some(title) = to_opt(Kaneko::find_in_children(param_root, "Parameter3"))
        .and_then(|p|to_opt(Kaneko::find_in_children(p, "Title")))
        .and_then(|t| to_opt(t.get_game_object()))
        .and_then(|go| to_opt(go.get_component::<TextMeshProUGUI>()))
    {
        let mid = if state == 1 { "MID_MENU_ACHIEVEMENT_COUNT_TOTAL" } else { "MID_SYS_Rating" };
        title.set_text_2(Mess::get(mid), true);
    }
    if let Some(hp_slash) = to_opt(Kaneko::find_in_children(param_root, "MaxValue")).map(|t| t.get_child(0)) {
        hp_slash.get_game_object().set_active(state == 0);
    }
    setter.m_now_hp().get_game_object().set_active(state == 0);
}
pub fn change_parameter_mode(setter: UnitStatusSetter, unit: Unit, state: u8, job: bool){
    let unit_index = unit.get_person().index() as i16;
    if !job {
        if (get_unit_status_mode(setter) == state) && (get_unit_status_person_index(setter) == unit_index) { return; }
    }
    adjust_titles(setter, state, false);
    set_unit_status_person_index(setter, unit_index);
    set_unit_status_mode(setter, state);
    match state {
        1 => {
            let mut total = 0;
            let mut total_other = 0;
            setter.m_capability().iter().for_each(|v| {
                let cap_index = v.m_capability_type().value;
                let grow_t = unit.get_capability_grow(cap_index, false);
                let diff =
                    if job { unit.get_job().get_diff_grow().get(cap_index) as i32 } else {
                        let personal = unit.get_person().get_grow().get(cap_index) as i32;
                        grow_t - personal
                    };
                set_param_value(v.into(), grow_t, diff, false);
                total += grow_t;
                total_other += diff;
            });
            set_param_value(setter.m_rating(), total, total_other, false);
        }
        2 => {
            let mut total = 0;
            let mut total_other = 0;
            let limit = unit.get_person().get_limit();
            let job = unit.get_job();
            setter.m_capability().iter().for_each(|v| {
                let cap_index = v.m_capability_type().value;
                let limit = limit.get(cap_index) as i32;
                let grow_t = job.get_limit().get(cap_index) as i32 + limit;
                let maxed = unit.get_capability(cap_index, false) >= grow_t;
                set_param_value(v.into(), grow_t, limit, maxed);
                total += grow_t;
                total_other += limit;
            });
            set_param_value(setter.m_rating(), total, total_other, false);
        }
        _ => {
            if !job { setter.set_data(unit, BattleInfo_Flags { value: 0 }); }
            setter.m_capability().iter().for_each(|v| { set_plus_minus_status_up(v.m_god_up_balloon(), true); });
            set_plus_minus_status_up(setter.m_rating().m_god_up_balloon(), true);
        }
    }
}
fn set_plus_minus_status_up(go: GameObject, plus: bool) {
    if let Some(plus_text) = to_opt(engage::app::Ut::find_child_component_2::<TextMeshProUGUI>(go, "+")){
        plus_text.set_text_2(if plus { "+" } else { "-" }, true);
    }
}
pub extern "C" fn unit_status_tick(_this: UnitStatus, _: OptionalMethod) {
    let go = UnitStatus::get_game_object();
    if !go.is_null() {
        let animator = go.get_component::<Animator>();
        let mut state = animator.get_current_animator_state_info(0);
        if state.is_name("Closed") {
            let n_time = state.get_normalized_time();
            if n_time.is_nan() || n_time < 1.0 { go.set_active(false); }
        }
        if !animator.get_bool("isOpening") { return; }
        let status = go.get_component::<UnitStatusSetter>();
        let prev_unit = status.m_prev_unit();
        if status.is_null() || prev_unit.is_null() { return; }
        if prev_unit.get_person().is_null() { return; }
        let index = prev_unit.get_person().index() as i16;
        if get_unit_status_person_index(status) != (index) {
            change_parameter_mode(status, prev_unit, 0, false);
            set_unit_status_person_index(status, index);
            return;
        }
        let left = Pad::is_trigger(NpadButton::zl());
        let right = Pad::is_trigger(NpadButton::zr());
        if left || right {
            toggle_parameter_change(status, prev_unit, right);
            GameSound::post_event("Decide", Character::null());
        }
    }
}
fn set_param_value(value: UnitStatusSetter_ValueParam, v: i32, diff: i32, is_limit: bool) {
    UnitStatusSetter::set_arrow_sprite(value.m_setter(), value.m_up_arrow(), diff);
    UnitStatusSetter::set_text_color(value.m_value(), 0, false);
    value.m_value().set_text_2(v.to_string(), true);
    value.m_god_up_balloon().set_active(diff != 0);
    if diff != 0 {
        if diff < 0 { value.set_balloon(diff.abs(), UnitStatusSetter_RingType::dark_god()); }
        else { value.set_balloon(diff.abs(), UnitStatusSetter_RingType::none()); }
        set_plus_minus_status_up(value.m_god_up_balloon(), diff > 0);
        UnitStatusSetter::set_text_color(value.m_god_up_value(), 0, false);
    }
    UnitStatusSetter::set_text_color(value.m_value(), 0, is_limit);
    value.m_god_buff_image().get_game_object().set_active(false);
}
// Help Text for Growth and Max Stat Display
fn help_battle_info_set_contents(this: HelpItemBattleInfo, setter: HelpParamSetter, _optional_method: OptionalMethod) {
    let go = UnitStatus::get_game_object();
    if !go.is_null() {
        let status = go.get_component::<UnitStatusSetter>();
        let state = get_unit_status_mode(status);
        let kind = this.m_type();
        if (state == 1 || state == 2) && kind.value == 1 {
            let frame = this.get_game_object();
            let unit = UnitInfo::get_unit(UnitInfo_Side::left());
            let help = Mess::get("MID_H_INFO_Rating");
            let mut str = help.to_rust_string();
            let mut total = 0;
            let mut personal = 0;
            let mut class = 0;
            let mut other = 0;
            if state == 1 { // Growth
                let grow = unit.get_person().get_grow();
                if !grow.is_zero() {
                    let job = unit.get_job().get_diff_grow();
                    for i in 0..10 {
                        personal += grow.get(i) as i32;
                        class += job.get(i) as i32;
                        total += unit.get_capability_grow(i, false);
                    }
                    other = total - personal - class;
                } 
                else {
                    let mut totals = 0;
                    for i in 0..10 {  totals += unit.get_capability_grow(i, false); }
                    if totals != 0 { str += format!("\n{} {}", Mess::get("MID_H_INFO_Param_Base"), totals).as_str(); }
                }
            }
            else {
                let p_limit = unit.get_person().get_limit();
                let j_limit = unit.get_job().get_limit();
                for i in 0..10 {
                    personal += p_limit.get(i) as i32;
                    class += j_limit.get(i) as i32;
                }
            }
            if personal != 0 { str += format!("\n{}: {}", Mess::get("MID_SORTIE_SKILL_CATEGORY_PERSON"), personal).as_str(); }
            if class != 0 { str += format!("\n{}: {}", Mess::get("MID_SYS_Class"), class).as_str(); }
            if other != 0 { str += format!("\n{}: {}", Mess::get("MID_SYS_Skill"), other).as_str(); }
            setter.set_fixed_text(frame, str);
        }
        else { unsafe { HelpItemBattleInfo::set_contents(this, setter) } }
    }
    else { unsafe { HelpItemBattleInfo::set_contents(this, setter) } }
}
fn help_capability_set_contents(this: HelpItemCapability, setter: HelpParamSetter, _optional_method: OptionalMethod) {
    let go = UnitStatus::get_game_object();
    if !go.is_null() {
        let status = go.get_component::<UnitStatusSetter>();
        let state = get_unit_status_mode(status);
        let kind = this.m_type();
        if (state == 1 || state == 2) && kind.value < 10 {
            let mut str = String::new();
            let frame = this.get_game_object();
            let unit = UnitInfo::get_unit(UnitInfo_Side::left());
            let help = CapabilityDefinition::get_help(kind.value);
            if state == 1 { // Growth
                let grow = unit.get_person().get_grow();
                let personal = unit.get_capability_grow(kind.value, true);
                if grow.is_zero() {
                    if personal != 0 { str = format!("{}: {}", Mess::get("MID_SORTIE_SKILL_CATEGORY_PERSON"), personal); }
                }
                else {
                    let total = unit.get_capability_grow(kind.value, true);
                    str = format!("{}: {}", Mess::get("MID_SORTIE_SKILL_CATEGORY_PERSON"), personal);
                    let mut job = unit.get_job().get_diff_grow().get(kind.value) as i32;
                    let mut work_skills_2 = false;
                    unit.m_mask_skill().m_list().iter().for_each(|e|{
                        let mut e = e.clone().get_skill();
                        let work = e.get_work().value;
                        if work == 2 {
                            job = e.calc_work(job);
                            work_skills_2 = true;
                        }
                    });
                    if job != 0 {
                        if work_skills_2 { str = setter.add_enhanced_string(str, format!("{}: ", Mess::get("MID_SYS_Class")), job).to_rust_string(); }
                        else { str += format!("\n{}: {}", Mess::get("MID_SYS_Class"), job).as_str(); }
                    }
                    let mut work_skills_2 = None;
                    unit.m_mask_skill().m_list().iter().for_each(|e|{
                        let mut e = e.clone().get_skill();
                        let work = e.get_work().value;
                        if work == 3 {
                            if !e.get_name().is_null() {
                                if work_skills_2 == None {
                                    let name = Mess::get(e.get_name()).to_rust_string();
                                    if name.len() > 2 { work_skills_2 = Some(name); }
                                }
                                else { work_skills_2 = Some(Mess::get("MID_SYS_Skill").to_rust_string()); }
                            }
                        }
                    });
                    if let Some(skill) = work_skills_2 { str += format!("\n{}: {}", skill, total - personal - job).as_str(); }
                }
            }
            else {
                let job = unit.get_job();
                let limit = job.get_limit().get(kind.value) as i32;
                let personal = unit.get_person().get_limit().get(kind.value) as i32;
                str = format!("{}: {}", Mess::get("MID_SYS_Class"), limit);
                if personal != 0 { str += format!("\n{}: {}", Mess::get("MID_SORTIE_SKILL_CATEGORY_PERSON"), personal).as_str(); }
            }
            if str.is_empty() { setter.set_fixed_text(frame, help); }
            else { setter.set_fixed_text(frame, format!("{}\n{}", help, str)); }
        }
        else { unsafe { HelpItemCapability::set_contents(this, setter) } }
    }
    else { unsafe { HelpItemCapability::set_contents(this, setter) } }
}

pub fn set_unit_status_mode(this: UnitStatusSetter, value: u8) { unity::field_set_value_at_offset(this, 0x1ba, value); }
pub fn get_unit_status_mode(this: UnitStatusSetter) -> u8 { unity::field_get_value_at_offset(this, 0x1ba) }
pub fn set_unit_status_person_index(this: UnitStatusSetter, value: i16) { unity::field_set_value_at_offset(this, 0x1bc, value); }
fn get_unit_status_person_index(this: UnitStatusSetter) -> i16 { unity::field_get_value_at_offset(this, 0x1bc) }