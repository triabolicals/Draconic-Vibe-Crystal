use engage::app::assettable::*;
// use unity::{Cast, Il2CppString};
// use crate::dvc::asset::new_accessory;

pub fn edit_result_for_gmap(result: AssetTable_Result) {
    let scale = if result.get_ride_model().is_null() { 4.8_f32 } else { 4.15_f32 };
    result.set_map_scale_all(scale);
}