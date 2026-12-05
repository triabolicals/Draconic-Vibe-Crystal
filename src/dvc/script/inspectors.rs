use engage::{
    app::{
        mapinspectors::*, mapinspector::*, pokeinspector::*, eachinspector::*,
        unitinspector::*, personinspector::*, interruptinspector::*,
        ScriptUtil, EachInspector, EventScript, 
        ISingletonClass_1Methods, IStructBase, IStructData_1Methods
    },
    List_1Ext,
    moon_sharp::interpreter::{dynvalue::*, script::*,  ITableMethods},
};
use engage::app::PersonData;
use crate::{DVCVariable, DVCVariables, gamedata::PersonPool};
use unity::{Cast, OptionalMethod, system::string::IIl2CppStringMethods};

fn person_index_convert(person_index: i32) -> Option<i32> {
    if DVCVariable::UnitRecruitment.get_value()  == 0 || person_index < 1 { return None; }
    if let Some(person) = crate::utils::to_opt(PersonData::try_get_2(person_index)){
        if let Some(person) = PersonPool::get_replacement_2(person, false){ return Some(person.index()); }
    }
    None
}
pub fn person_is_inspected(person: PersonData) -> bool {
    let index = person.index();
    let inspectors = MapInspectors::get_instance();
    inspectors.m_inspectors().iter().any(|i| person_in_inspector(i, index))
}

pub fn adjust_person_map_inspectors() {
    if DVCVariables::get_chapter_index() == 26 {
        let script = EventScript::get_instance().m_global_table();
        script.set("temp_x_start", DynValue::new_number(1.0));
        script.set("temp_x_end", DynValue::new_number(29.0));
        script.set("temp_z_start", DynValue::new_number(17.0));
        script.set("temp_z_end", DynValue::new_number(23.0));
        return;
    }
    let inspectors = MapInspectors::get_instance();
    let free_deploy = DVCVariable::UnitDeployment.get_value() == 3;
    inspectors.m_inspectors().iter().for_each(|inspector|{ adjust_inspector(inspector, free_deploy); });
}

fn adjust_inspector(inspector: MapInspector, free_deploy: bool) {
    let kind = inspector.get_kind();
    let chapter_index = DVCVariables::get_chapter_index();
    if !inspector.get_function().is_null() {
        let func_name = ScriptUtil::get_func_name(inspector.get_function());
        //if let Some(r) = il2str(func_name){
            let hash =  func_name.get_hash_code();
            /*
            println!("Function Name: {} [{}], Kind: {} ({})", r,  hash, inspector.get_class().raw().get_name(), kind.value);
            if kind.value == 1 {
                println!("Turn Min/Max {} / {} Force; {}",
                         unity::field_get_value_at_offset::<i32>(inspector, 0x30),
                         unity::field_get_value_at_offset::<i32>(inspector, 0x34),
                         unity::field_get_value_at_offset::<i32>(inspector, 0x38),
                );
            }
             */
            if chapter_index == 53 && -348564208 == hash {
                let func = EventScript::get_instance().m_global_table().get("EngageAttackCheck");
                if !func.is_null() { inspector.set_condition(func); }
                return;
            }
        // }
    }
    if free_deploy {
        if kind == MapInspector_Kind::escape() {
            if let Some(poke) = inspector.try_cast::<PokeInspector>() {
                let person =  poke.m_person();
                if person == 1 { poke.set_m_person(-1); }
                else if let Some(p) = person_index_convert(person){ poke.set_m_person(p); }
            }
            return;
        }
        if kind == MapInspector_Kind::fixed() {
            if let Some(unit) = inspector.try_cast::<UnitInspector>(){
                let person =  unit.m_person();
                if person == 1 { unit.set_m_person(-1); }
                else if let Some(p) = person_index_convert(person){ unit.set_m_person(p); }
            }
            return;
        }
        if kind == MapInspector_Kind::talk() {
            if let Some(talk) = inspector.try_cast::<EachInspector>(){
                if talk.m_from_person() == 1 { talk.set_m_from_person(-1); }
                if let Some(to) = person_index_convert(talk.m_to_person()) { talk.set_m_to_person(to); }
            }
            return;
        }
    }
    if let Some(inspector) = inspector.try_cast::<EachInspector>() {
        if let Some(person) = person_index_convert(inspector.m_from_person()) { inspector.set_m_from_person(person); }
        if let Some(person) = person_index_convert(inspector.m_to_person()) { inspector.set_m_to_person(person); }
    }
    else if let Some(inspector) = inspector.try_cast::<PokeInspector>() {
        if let Some(person) = person_index_convert(inspector.m_person()) { inspector.set_m_person(person); }
    }
    else if let Some(inspector) = inspector.try_cast::<PersonInspector>() {
        if let Some(person) = person_index_convert(inspector.m_person()) { inspector.set_m_person(person); }
    }
    else if let Some(inspector) = inspector.try_cast::<UnitInspector>() {
        if let Some(person) = person_index_convert(inspector.m_person()) { inspector.set_m_person(person); }
    }
    else if let Some(inspector) = inspector.try_cast::<InterruptInspector>() {
        if let Some(person) = person_index_convert(inspector.m_person()) { inspector.set_m_person(person); }
    }
}
fn person_in_inspector(inspector: MapInspector, person: i32) -> bool {
    inspector.try_cast::<EachInspector>().map(|i| person == i.m_from_person() || person == i.m_to_person())
        .or_else(|| inspector.try_cast::<PokeInspector>().map(|i| person == i.m_person()))
        .or_else(|| inspector.try_cast::<UnitInspector>().map(|i| person == i.m_person()))
        .or_else(|| inspector.try_cast::<PersonInspector>().map(|i| person == i.m_person()))
        .or_else(|| inspector.try_cast::<InterruptInspector>().map(|i| person == i.m_person()))
        .unwrap_or(false)
}
pub fn turn_common_inspector_is_eanble(this: MapInspector, turn: i32, current_force: i32, _optional_method: OptionalMethod) -> bool {
    let min = unity::field_get_value_at_offset::<i32>(this, 0x30);
    let max = unity::field_get_value_at_offset::<i32>(this, 0x34);
    let force = unity::field_get_value_at_offset::<i32>(this, 0x38);
    if (min < 0 || min <= turn) && (max < 0 || turn <= max) && this.is_value(force, current_force) {
        let condition = this.get_condition();
        let cond = this.is_condition();
        if cond && !condition.is_null() {
            if condition.m_type().value == 10 { return EventScript::get_instance().call(condition).get_boolean(); }
        }
        cond
    }
    else { false }
}
pub fn unit_inspector_is_eanble(this: MapInspector, current_person: i32, current_force: i32, _optional_method: OptionalMethod) -> bool {
    let person = unity::field_get_value_at_offset::<i32>(this, 0x30);
    let force = unity::field_get_value_at_offset::<i32>(this, 0x34);
    let is_person =  this.is_value(person, current_person);
    let is_force = this.is_value(force, current_force);
    if is_person && is_force {
        let condition = this.get_condition();
        let cond = this.is_condition();
        if cond && !condition.is_null(){
            if condition.m_type().value == 10 { return EventScript::get_instance().call(condition).get_boolean(); }
        }
        cond
    }
    else { false }
}