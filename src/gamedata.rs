pub use engage::{
    ext::{List_1Ext, GameVariableManager},
    system::collections::generic::IList_1Methods,
    app::{
        structdictionary_1::*, structtemplate_1::*,
        structdata_1::*, structbase::*,
        goddata::*, unit::*, persondata::*, itemdata::*, random_2::*, skilldata::*, skillarray::*,
        jobdata::*, chapterdata::*, musicdata::*, interactdata::*, godgrowthdata::*, cookdata::*,
        ringdata::*, bitfield32::*, force::*, unitpool::*, godpool::*, godunit::*,
        ICapabilityBase_1Methods, Mess_IconCategory,
    },
    Mess,
};
use std::{
    collections::HashMap,
    sync::OnceLock,
    io::{Cursor, Read}
};
use super::*;
use crate::{utils::to_opt, utils::{il2str}};
mod skill;
mod person;

pub use {person::PersonPool, skill::*, };

use outfit_core::Randomizer;
use crate::gamedata::person::PlayableCharacter;

pub static RANDOMIZER_DATA: OnceLock<GameData> = OnceLock::new();

pub struct GameData {
    pub interactions: Vec<i32>,
    pub skill_pool: SkillPool,
    pub person_pool: PersonPool,
    pub chapter_rec_level: Vec<u8>,
}
impl GameData {
    pub fn init() -> Self {
        GodData::get_list().iter().filter(|g| g.get_gid().to_rust_string().contains("GID_相手"))
            .for_each(|g|{ 
                g.set_force_type(Force_Type::enemy());
                let gbid = g.get_gid().to_rust_string().replace("GID_", "GBID_");
                g.set_gbid(gbid);
            });
        Self {
            interactions: InteractData::get_list().iter().map(|data| data.get_flag().m_value()).collect(),
            chapter_rec_level: ChapterData::get_list().iter().map(|v| v.get_recommended_level()).collect(),
            person_pool: PersonPool::init(),
            skill_pool: SkillPool::init(),
        }
    }
    pub fn get() -> &'static Self { RANDOMIZER_DATA.get_or_init(||Self::init()) }
}
fn engrave_power_dis(rng: Random_2) -> i32 {
    let mut rn= rng.get_value_2(45);
    let threshold = [13, 12, 8, 6, 4, 3, 2, 1];
    let mut out = 0;
    for x in threshold {
        if rn < x { break; }
        else {
            out += 1;
            rn -= x;
        }
    }
    if rng.get_value_2(2) == 0 { out = -out; }
    out
}
pub const EMBLEM_SYNC_0: [i32; 57] = [
    -603137650, 768351239, 899393864, -1872726531, 1597801425, 1249281637,
    1706425885, 1428191993, 41966970, 188563602, 1350039474, 1238512915,
    -1158568192, -1535470911, 1107308702, 106021179, -679359997, 529226951, -505580457,

    29919765, -1650640255, 1467048018, 1723834087, 0, 2100465602,
    440730205, -896060322, 933055321, 0, 587764787, 1166279381,
    112775702, -610536379, 1304256837, -1255989066, 871049068, 432092216, 1920560263,

    -433480857, 191665449, 0, -1301523378, 0, 0,
    0, 0, 0, 0, 1349984976, 446418448,
    0, 1124471852, 311591062, 0, 0,0, 0
];