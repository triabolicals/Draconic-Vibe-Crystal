pub use engage::{
    app::{eventscript::*, IItemDataMethods, IPersonDataMethods, ScriptUnit},
    EventScriptExt,
    moon_sharp::interpreter::{dynvalue::*, script::*, ITableMethods},
};
use crate::{enums::PIDS, };
use super::*;

pub(crate) mod chapter;
pub mod common;

pub extern "C" fn install_dvc_script_functions(script: EventScript) {
    chapter::install_chapter_script_functions(script);
    script.register_function("PlayerGender", dvc_alear_is_female);
    script.register_function("IsAlearFemale", is_alear_female);
    if DVCVariables::get_sequence() == 4 { 
        script.register_action("UnitJoin", unit_join);
        script.register_action("UnitJoinSilent", unit_join_silent);
    }
}
extern "C" fn unit_join(args: Array<DynValue>, _: OptionalMethod) {
    let is_base_game_person = args.iter().filter_map(|d| il2str(d.get_string())).any(|pid| PIDS.contains(&pid.as_str()));
    if is_base_game_person { ScriptUnit::unit_join(args); }
}
extern "C" fn unit_join_silent(args: Array<DynValue>, _: OptionalMethod) {
    let is_base_game_person = args.iter().filter_map(|d| il2str(d.get_string())).any(|pid| PIDS.contains(&pid.as_str()));
    if is_base_game_person { ScriptUnit::unit_join_silent(args); }
}
extern "C" fn dvc_alear_is_female(_args: Array<DynValue>, _: OptionalMethod) -> DynValue{ DynValue::new_number(DVCVariable::LueurGender.get_value() as f64) }
extern "C" fn is_alear_female(_args: Array<DynValue>, _: OptionalMethod) -> DynValue { DynValue::new_boolean(DVCVariable::LueurGender.get_value() == 2) }