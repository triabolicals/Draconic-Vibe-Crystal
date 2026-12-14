pub use engage::{
    system::{
        Action_1, IAction_1, IAction_1Methods,
        Action, IAction, IActionMethods,
        collections::generic::{List_1, IList_1Methods, }
    },
    List_1Ext,
    app::{
        Pad, IPadMethods, ISingletonClass_1Methods,
        basicmenu::{*, BasicMenu, IBasicMenuMethods, IBasicMenu, BasicMenu_Result},
        BasicMenuSelect, IBasicMenuSelectMethods,
        BasicMenuItem_Attribute, BasicMenuItem, IBasicMenuItemMethods, IBasicMenuItem,
        IBasicMenuItemContentMethods,
        BasicMenuContent, IBasicMenuContentMethods,
        ProcInst, IProcInstMethods, IProcInst,
    },
    nn::hid::NpadButton,
    unity_engine::IGameObjectMethods,
};
pub use unity::{prelude::*, Array};

pub mod dialog;
pub mod unitedit;

pub fn inject_menu_classes() {
    
}