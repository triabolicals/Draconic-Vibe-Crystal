use engage::app::{IStructData_1Methods, IStructDataArray_1Methods, IUnitItemMethods, ItemRefineData, RewardData};
use outfit_core::Randomizer;
use super::*;
mod database;
mod weapondata;

pub use database::WeaponDatabase;
pub use weapondata::*;

use crate::{dvc::DVCBlackLists, gamedata::SkillsList, utils::il2str};

const IGNORE_ENGAGED_WEAPONS: [i32; 20] = [
    1289009980, -101547632, -101548587, -101544608, -101554205,     // Summon Orbs
    469983119, 898215729, -190984576, -1471153190, 2025742308, -1804827065,  // Soren's Engage Attack
    -995061575,     // DragonFang
    -274748847, -1933509512, 2110300068, -1226553927, 198021091, 1513424165, 286836064, 1971990369  // Tiki Divine Blessing
];

#[derive(Copy, Clone, PartialOrd, PartialEq)]
#[repr(i32)]
pub enum RandomItemReplacementType {
    Script,
    Exploration,
    Drop,
    Reward,
}
impl RandomItemReplacementType {
    pub fn get_exclusion(self, with_rare: bool, max_price: i32) -> RandomItemExclusion {
        let mut out = RandomItemExclusion{
            use_type_exclusion: if self == Self::Exploration { 0xF802100082 } else { 0xFF02128080 },
            kind_exclusion: 0,
            max_price,
            rare_item: with_rare,
            kind: self,
        };
        if !DVCVariables::has_dlc() { out.use_type_exclusion |= 0x30000000000; }    // No DLC Seals
        match self {
            RandomItemReplacementType::Script => { out.kind_exclusion |= 0x1D800; }
            RandomItemReplacementType::Exploration => {
                let exploration = DVCVariable::ExplorationItem.get_value();
                if exploration & 1 != 0 { out.use_type_exclusion |= 0x200000000; }  // Gifts
                if exploration & 2 != 0 { out.use_type_exclusion |= 0x100020000; }  // Food
                out.kind_exclusion |= 0x3B7E;
            }
            RandomItemReplacementType::Drop => {
                out.use_type_exclusion |= 0x300020000;
                out.kind_exclusion |= 0x3CC00;
            }
            RandomItemReplacementType::Reward => { out.kind_exclusion |= 0x3800; }
        };
        out
    }
}
pub struct RandomItemExclusion {
    use_type_exclusion: i64,
    kind_exclusion: i64,
    max_price: i32,
    rare_item: bool,
    kind: RandomItemReplacementType,
}
impl RandomItemExclusion {
    pub fn check_item(&self, item: ItemData) -> bool {
        let use_type = 1 << item.get_use_type().value as i64;
        let k = item.get_kind().value;
        let price = item.get_price();
        let kind = 1 << k as i64;
        let flag_value = item.get_flag().m_value();
        if k == 13 && item.get_inventory() > 0 { false }
        else if flag_value & 250 != 0 || self.use_type_exclusion & use_type != 0 || self.kind_exclusion & kind != 0 { false }
        else {
            if (flag_value & 1 != 0 || !item.get_equip_condition().is_null()) && !self.rare_item { item.is_inventory() == (item.get_inventory() == 0) }
            else if use_type == 42 && (self.kind == RandomItemReplacementType::Reward || item.get_power() <= 200) { true }
            else if k == 18 {
                match self.kind {
                    RandomItemReplacementType::Drop => { price <= 2000 && price >= 500 }
                    RandomItemReplacementType::Exploration => { price <= 500 }
                    _ => { price <= 10000 }
                }
            }
            else if k == 17 { price <= 1000 && price >= 100 }
            else { price <= self.max_price }
        }
    }
}
pub struct ItemPool {
    pub engage_items: EngageItems,
    pub has_reward: bool,
    pub has_well: bool,
    pub weapon_db: WeaponDatabase,
    pub pool: Vec<i32>,
    pub refine_iid: Vec<i32>,
    pub personal: Vec<PersonalWeaponData>,
    pub stats: Vec<DefaultWeaponData>,
}


pub struct PersonalWeaponData {
    pub hash: i32,
    pub flag: i32,
    pub kind: i32,
    pub ranges: (u8, u8),
    pub equip_condition: Option<String>,
    pub give: SkillsList,
    pub equip: SkillsList,
}
impl PersonalWeaponData {
    pub fn from_data(item_data: ItemData) -> Self {
        Self {
            kind: item_data.get_kind().value,
            hash: item_data.hash(),
            flag: item_data.get_flag().m_value(),
            ranges: (item_data.get_range_i(), item_data.get_range_o()),
            equip_condition: il2str(item_data.get_equip_condition()),
            give: SkillsList::from_skill_array(item_data.get_give_skills()),
            equip: SkillsList::from_skill_array(item_data.get_equip_skills()),
        }
    }
    pub fn reset(&self) {
        let data = ItemData::try_get_from_hash(self.hash);
        data.get_flag().set_m_value(self.flag);
        data.set_range_i(self.ranges.0);
        data.set_range_o(self.ranges.1);
        data.set_kind(ItemData_Kinds{value: self.kind});
        if let Some(equip) = self.equip_condition.as_ref() { data.set_equip_condition(equip.clone()); }
        else { data.set_equip_condition(Il2CppString::null()); }
        self.give.set_skill_array(data.get_give_skills());
        self.equip.set_skill_array(data.get_equip_skills());
    }
}

impl ItemPool {
    pub fn init() -> Self {
        item_help_edit();
        let has_well = ["アイテム交換_期待度１", "アイテム交換_期待度２", "アイテム交換_期待度３", "アイテム交換_期待度４", "アイテム交換_期待度５"].iter().all(|&x| !RewardData::get(x.into()).is_null());
        let has_reward = ["DLC購入特典0", "DLC購入特典1", "Patch0特典", "Patch3特典"].iter().all(|&x| !RewardData::get(x.into()).is_null());
        let bl = DVCBlackLists::get_read();
        let refine_iid =
            ItemData::get_list().iter()
                .filter(|i| !ItemRefineData::try_get_from_item(*i).is_null())
                .map(|i| i.hash())
                .collect::<Vec<i32>>();

        let personal = ["IID_リベラシオン", "IID_リベラシオン改_ノーマル", "IID_リベラシオン改", "IID_ミセリコルデ"]
            .into_iter().map(|v| PersonalWeaponData::from_data(ItemData::get(v.into()))).collect();

        let stats = ItemData::get_list().iter().filter(|x| x.is_weapon()).map(|x| DefaultWeaponData::new(x)).collect();
        Self {
            stats, personal, refine_iid, has_well, has_reward,
            engage_items: EngageItems::init(),
            weapon_db: WeaponDatabase::init(),
            pool:
            ItemData::get_list()
                .iter()
                .filter(|&x|
                    x.index() > 2 && x.get_flag().m_value() & 251822590 == 0 &&
                        bl.item.allowed_index(x.index()) && (x.get_price() != 100 || x.get_kind().value > 15)
                )
                .map(|x| x.hash()).collect(),
        }
    }
    pub fn reset(&self) {
        self.stats.iter().for_each(|v|{ v.reset(); });
        self.personal.iter().for_each(|v|{ v.reset(); });
    }
    pub fn get_weapon_level_drop() -> i32 {
        let completed = DVCVariables::chapter_number_complete(false);
        if completed < 4 { 1 }
        else if completed < 10 { 2 }
        else if completed < 17 { 3 }
        else if completed < 23 { 4 }
        else { 6 }
    }
    pub fn random_item(&self, item_type: RandomItemReplacementType, allow_rare: bool) -> Il2CppString {
        let rng = Random_2::get_system();
        let chapters = DVCVariables::chapter_number_complete(true);
        let weapon_level = Self::get_weapon_level_drop();
        let extra_rate = 5 + 2 * (chapters / 6);
        if item_type != RandomItemReplacementType::Exploration && rng.get_value_2(100) <= extra_rate {
            if let Some(v) = self.weapon_db.extra_items.get_random_element(rng).map(|&h| ItemData::try_get_from_hash(h)) { return v.get_iid() }
        }
        let price =
            if item_type == RandomItemReplacementType::Reward { 4000 + chapters * 250 }
            else if chapters < 6 { 1500 } else { 420 * chapters };

        let exclusion = item_type.get_exclusion(allow_rare, price);
        loop {
            if let Some(random_item) = self.pool.get_random_element(rng).map(|v| ItemData::try_get_from_hash(*v)) {
                if exclusion.check_item(random_item) {
                    if random_item.is_weapon() && random_item.m_weapon_level().value > weapon_level { continue; }
                    return random_item.get_iid()
                }
            }
        }
    }
}
pub struct EngageItems{
    pub weapons: Vec<i32>,
    pub bows: Vec<i32>,
    pub non_weapons: Vec<i32>,
    pub enemy: Vec<(String, i32)>,
}

impl EngageItems {
    pub fn init() -> Self {
        let mut no_normal: Vec<i32> = Vec::new();
        let mut weapons: Vec<i32> = Vec::new();
        let mut bows: Vec<i32> = Vec::new();
        let mut non_weapons: Vec<i32> = Vec::new();
        let mut enemy: Vec<(String, i32)> = Vec::new();
        ItemData::get_list().iter()
            .filter(|i| !IGNORE_ENGAGED_WEAPONS.contains(&i.hash()) && Mess::get(i.get_name()).to_string().len() > 2 && !i.get_icon().is_null() && is_valid_engage_weapon(*i))
            .for_each(|item| {
                let iid = item.get_iid().to_string();
                let kind = item.get_kind().value;
                let hash = item.hash();
                if iid.contains("_M0") || iid.contains("_E00") || iid.contains("_G00") { enemy.push((iid.clone(), hash)); }
                if !iid.contains("_通常") && ItemData::get(format!("{}_通常", item.get_iid()).into()).is_null() && kind < 10 && item.get_use_type().value == 1 { no_normal.push(hash); }
                match kind {
                    1|2|3|5|6|8|9 => { weapons.push(hash); }
                    4 => { bows.push(hash); }
                    _ => { non_weapons.push(hash); }
                }
            });
        Self { weapons, bows, non_weapons, enemy }
    }
}

fn is_valid_engage_weapon(item_data: ItemData) -> bool {
    let flag = item_data.get_flag().m_value();
    if flag & 131 != 131 || item_data.index() < 3 { false }
    else {
        let kind = item_data.get_kind().value;
        let use_type = item_data.get_use_type().value;
        if kind == 10 { true }
        else if kind < 10 {
            let stats = item_data.get_hit() + item_data.get_critical() + item_data.get_avoid() + item_data.get_power() as i16;
            stats > 0 && (use_type < 15 && use_type != 7) && item_data.get_range_o() < 255 && item_data.get_equip_condition().is_null()
        }
        else { false }
    }
}


