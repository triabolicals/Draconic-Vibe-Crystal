use engage::{
    app::{
        eventdemosequence::*, IRandom_2Methods,
        ISingletonProcInst_1Methods, Random_2, Gender,
        IProcInst, IStructBase, IUnitMethods,
        Mess, Proc, ProcInst, ProcVoidMethod, UnitPool
    },
    combat::{ICharacterAppearance, ICharacterAssetT_1Methods},
    system::{collections::generic::IDictionary_2Methods, IDelegate},
    ProcVoidMethodExt,
};
use outfit_core::{get_outfit_data, Randomizer};
use unity::{MethodInfo, prelude::OptionalMethod};
use super::*;
use crate::{gamedata::PersonPool};
use crate::enums::MPIDS;
use crate::utils::to_opt;
// const CREATE_CHARACTER: &'static str = "キャラ配置";
const SET_BACKGROUND: &'static str = "背景";
// const SET_SCENE_CAMERA: &'static str = "シーンカメラ";
const SOUND_EVENT: &'static str = "サウンドイベント";
const CHARACTER_SET_ANIMATOR: &'static str = "キャラアニメーター切替";
const PLAY_CHARACTER_MOTION: &'static str = "キャラモーション再生";
const SHOW_PICTURE: &'static str = "一枚絵表示";
const HIDE_PICTURE: &'static str = "一枚絵非表示";
const DIMITRI_JUMPS: &[(&'static str, i32)] = &[
    ("_2_#003", 1), ("_2_#011", 4), ("_2_#016", 1), ("_2_#023", 3), ("_2_#027", 5), ("OP2_#007", 4), ("3_#004", 1)
];
const JUMPS: &[(&'static str, i32)] = &[("_2_#002", 3), ("_2_#010", 100), ("OP2_#005", 100), ("3_#003", 10)];

pub fn event_demo_proc_edit(proc: ProcInst){
    if let Some(proc) = proc.try_cast::<EventDemoSequence>() {
        let descs = proc.m_descs();
        descs.set(5, Proc::call_2(ProcVoidMethod::from_fn(proc, event_demo_sequence_load_load_event_cmd).unwrap()));
    }
}
fn replace_event_demo_function(key: &'static str, func: *const u8){
    let instance = EventDemoSequence::get_instance();
    let dictionary = instance.m_func_dictionary();
    let (found, fun) = dictionary.try_get_value(key.into());
    if !fun.is_null() && found { fun.set_method_ptr(unsafe { std::mem::transmute(func) }); }
}
fn add_event_demo_function(key: &'static str, method_info: &'static MethodInfo){
    let instance = EventDemoSequence::get_instance();
    let dictionary = instance.m_func_dictionary();
    dictionary.add(key.into(), EventDemoSequence_CmdFunc::new(instance.into(),  method_info.into()));
}
fn set_character_animator(this: EventDemoSequence, cmd_info: EventDemoSequence_CmdInfo, _: OptionalMethod) -> EventDemoSequence_EventCmdResult {
    let args = cmd_info.get_args();
    if args.len() < 2 {     return this.func_character_set_animator(cmd_info); }
    let arg2 = args.get(1).to_rust_string();
    if let Some((path, anim)) = arg2.rsplit_once('/'){
        let db = get_outfit_data();
        let mut anim_gender = Gender::none();
        if anim.starts_with("AOC") {
            if anim.ends_with("F") { anim_gender = Gender::female(); }
            else if anim.ends_with("M") { anim_gender = Gender::male(); }
        }
        else if anim.starts_with("UAS_") {
            if anim.ends_with("F") { anim_gender = Gender::female(); }
            else if anim.ends_with("M"){ anim_gender = Gender::male(); }
        }
        if anim_gender != Gender::none() {
            let dress_gender = to_opt(this.get_character_appearance(args.get(0), true))
                .and_then(|app| to_opt(app.assets().get(1)))
                .and_then(|a| to_opt(a.get_name()))
                .map(|dress| db.get_dress_gender(dress))
                .unwrap_or_else(|| Gender::none());
            if dress_gender == Gender::none() { return this.func_character_set_animator(cmd_info); }
            if anim.contains("UAS") {
                let mut changed = false;
                if dress_gender != anim_gender {
                    if anim == "UAS_Sdk0AM" {
                        args.set(1, format!("{}/UAS_Sds0AF", path).into());
                        changed |= true;
                    }
                    else if anim == "UAS_Sdp0AF" {
                        args.set(1, format!("{}/UAS_Sdk0AM", path).into());
                        changed |= true;
                    }
                }
                if !changed {
                    if let Some(unit) = to_opt(UnitPool::get_from_person_2(args.get(0), false)).filter(|v| v.get_move_type().value == 1) {
                        let hash = unit.get_job().hash();
                        if let Some(anim) = db.anims.job_anims.iter().find(|j| j.hash == hash && dress_gender == j.gender && j.mode_1.is_some()).and_then(|j| j.mode_1.as_ref()) {
                            args.set(1, format!("{}/{}", path, anim).into());
                            changed |= true;
                        }
                    }
                }
                if !changed && dress_gender != anim_gender {
                    let mut new_uas = anim.to_string();
                    if dress_gender == Gender::female() { new_uas.replace_last("M", "F"); } else { new_uas.replace_last("F", "M"); }
                    if db.anims.uas.contains(&new_uas) { args.set(1, format!("{}/{}", path, new_uas).into()); }
                }
            }
        }
    }
    this.func_character_set_animator(cmd_info)
}
#[unity::callback]
#[allow(unused)]
extern "C" fn jump_to_number(this: EventDemoSequence, cmd_info: EventDemoSequence_CmdInfo, method_info: OptionalMethod) -> EventDemoSequence_EventCmdResult {
    let arg = cmd_info.get_args().get(0);
    let arg_str = arg.to_rust_string();
    if let Some(number) = arg_str.parse::<i32>().ok() {
        let current_mess_index = this.m_cur_mess_label_index();
        this.set_m_cur_mess_label_index(current_mess_index + number);
        this.set_m_cur_cmd_info_index(0);
        this.set_m_event_cmd_seq(EventDemoSequence_EventCmdSeq::before_talk());
        return EventDemoSequence_EventCmdResult::retry();
    }
    EventDemoSequence_EventCmdResult::r#continue()
}

pub fn event_demo_function_edit() {
    replace_event_demo_function(CHARACTER_SET_ANIMATOR, set_character_animator as _);
    add_event_demo_function("SKIP", jump_to_number_method_info());
}

extern "C" fn event_demo_sequence_load_load_event_cmd(this: EventDemoSequence, _method_info: OptionalMethod) {
    let mess = this.m_mess_file_name().to_rust_string();
    let demo_name = this.m_demo_name().to_rust_string();
    event_demo_function_edit();
    if mess.contains("G007"){
        Mess::load(mess.as_str());
        let mut counter = 1;
        loop {
            let label = format!("{}_#{:03}", demo_name, counter);
            if !Mess::is_exist(label.as_str()) { return; }
            let (_found, before, after) = Mess::get_event_cmd_text_2(label.as_str());
            this.m_event_cmd_text_exec_before().add(label.as_str().into(), before);
            this.m_event_cmd_text_exec_after().add(label.as_str().into(), after);
            counter += 1;
        }
    }
    if mess.starts_with("R_") && mess.split('_').count() == 3 && !Mess::is_file_exist(mess.as_str()){
        let demo_name = this.m_demo_name().to_rust_string();
        let new =
            if demo_name.contains("RELIANCE_S") { format!("R_Lueur_{}", MPIDS[Random_2::get_system().get_value_2(40) as usize + 1].trim_start_matches("MPID_")) }
            else { asset::other::OtherAssetData::get().reliance.get_random_element(Random_2::get_system()).unwrap().clone() };

        this.set_m_mess_file_name(new.as_str().into());

        let person_pool = PersonPool::get();
        let mpids = mess.split("_").collect::<Vec<&str>>();
        let mpids2 = new.split("_").collect::<Vec<&str>>();
        let unit_a = person_pool.pids.iter().position(|v| v.1 == mpids[1]);
        let unit_b =  person_pool.pids.iter().position(|v| v.1 == mpids[2]);
        let unit_c = person_pool.pids.iter().position(|v| v.1 == mpids2[1]);
        let unit_d = person_pool.pids.iter().position(|v| v.1 == mpids2[2]);
        let ab = unit_a.zip(unit_b);
        let cd = unit_c.zip(unit_d);
        if let Some(((a, b), (c, d))) = ab.zip(cd) {
            Mess::load(new.as_str());
            let (a1, a2) = if Random_2::get_system().get_value() & 1 == 1  { (a, b) } else { (b, a) };
            let pid_c = person_pool.pids[c].0.as_str();
            let pid_d = person_pool.pids[d].0.as_str();
            dvc::mess::puppet::edit_demo_mess_for_reliance(new.as_str().into(), pid_c, pid_d, a1 as i32, a2 as i32);
            dvc::mess::puppet::edit_reliance_talk_character(new.as_str().into(),c as i32, d as i32, a1 as i32, a2 as i32);
            let mut counter = 1;
            loop {
                let label = format!("{}_#{:03}", demo_name, counter);
                if !Mess::is_exist(label.as_str()) { break; }
                let (_found, before, after) = Mess::get_event_cmd_text_2(label.as_str());
                this.m_event_cmd_text_exec_before().add(label.as_str().into(), before);
                this.m_event_cmd_text_exec_after().add(label.as_str().into(), after);
                counter += 1;
            }
            return;
        }
    }
    this.load_event_cmd();
}
