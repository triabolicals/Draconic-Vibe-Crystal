use super::*;
use engage::{
    app::{transporter::*, unititem::*, unititemlist::*, },
};
use crate::dvc::unit::for_each_unit;

pub fn process_non_unit_inventory_item(unit_item: UnitItem) {
    let kind = unit_item.m_item().get_kind().value;
    let user_data = DVCVariables::user_data();
    let price = unit_item.m_item().get_price();
    match kind {
        14 => { user_data.set_refine_iron(user_data.get_refine_iron() + 1); }
        15 => { user_data.set_refine_steel(user_data.get_refine_steel() + 1); }
        16 => { user_data.set_refine_silver(user_data.get_refine_silver() + 1); }
        17 => { user_data.set_m_piece_of_bond(user_data.get_piece_of_bond() + price); }
        18 => { user_data.set_m_gold(user_data.m_gold() + price); }
        _ => { unit_item.m_item().add_inventory(1); }
    }
}
pub fn adjust_non_unit_items_inventory() {
    for x in 0..999 {
        let item = Transporter::get(x);
        let i = item.m_unit_item().m_item();
        if i.index() > 3 && (i.get_kind().value > 13 || i.is_inventory()) {
            process_non_unit_inventory_item(item.m_unit_item());
            Transporter::delete(x);
        }
    }
    for_each_unit(25u32, |unit| {
        let mut changed = false;
        let list = unit.get_item_list();
        list.m_unit_items().iter().filter(|ui| ui.m_item().is_inventory() || ui.m_item().get_kind().value > 13)
            .for_each(|ui| {
                process_non_unit_inventory_item(ui);
                ui.dispose();
                changed = true;
            });
        if changed && !unit.get_god_unit().is_null() { list.put_engage_item(unit.get_god_unit(), unit.is_engaging_2()); }
    });
}