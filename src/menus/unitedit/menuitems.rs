pub use engage::{
    app::{basicmenu::*, basicmenuitem::*, accessorymenuitem::*, basicmenucontent::*, basicmenuitemcontent::*},
};
use engage::system::{Action, Action_1, IAction_1Methods};


pub mod skillselection;
pub mod fileselect;
pub mod unitselect;
pub mod weapon;
pub mod submenu;
pub fn inject_menu_items() {
    crate::utils::register_class::<fileselect::FileSelectMenuItem>();
    crate::utils::register_class::<fileselect::NewFileMenuItem>();
    crate::utils::register_class::<skillselection::SkillMenuItem>();
    crate::utils::register_class::<weapon::WeaponAptMenuItem>();
    crate::utils::register_class::<unitselect::UnitSelectMenuItem>();
    crate::utils::register_class::<submenu::UnitSubMenuItem>();
}