use std::collections::HashMap;
use skyline::patching::Patch;
use super::*;
use crate::{utils::to_opt};

#[derive(PartialEq, Clone)]
pub enum EngageRandoSet {
    MustBow,
    Any,
    MustWeapon,
}

pub struct EngageItemRandomizer  {
    pub random_engage_atk: HashMap<i32, i32>,
    pub random_non_engage_atk: HashMap<i32, i32>,
    pub byleth_bow: bool,
}

impl EngageItemRandomizer {
    pub fn init() -> Self {
        Self {
            random_engage_atk: HashMap::new(),
            random_non_engage_atk: HashMap::new(),
            byleth_bow: false,
        }
    }
    pub fn randomize(&mut self, data: &GameData, engage_attacks: &EngageAttackRandomizer) {
        self.byleth_bow = false;
        let types_non_rand: Vec<_> =
            data.emblem_pool.emblem_data.iter()
                .map(|data| {
                    let skill = SkillData::try_get_from_hash(data.engage_atk);
                    let mask = skill.get_weapon_prohibit().m_value();
                    if skill.get_sid().to_rust_string().contains("リンエンゲージ技") || (mask != 0 && mask & 16 == 0) { EngageRandoSet::MustBow }
                    else if mask != 0 { EngageRandoSet::MustWeapon } else { EngageRandoSet::Any }
            }).collect();

        let types_rand: Vec<_> =
            engage_attacks.atks.iter().map(|x| {
                to_opt(SkillData::try_get_from_hash(x.engage_atk))
                    .map(|skill| {
                        let mask = skill.get_weapon_prohibit().m_value();
                        if skill.get_sid().to_rust_string().contains("リン") || (mask != 0 && mask & 16 == 0) { EngageRandoSet::MustBow }
                        else if mask != 0 { EngageRandoSet::MustWeapon } else { EngageRandoSet::Any }
                    }).unwrap_or(EngageRandoSet::Any)
            }).collect();

        self.random_engage_atk.clear();
        self.random_non_engage_atk.clear();
        let mut weapon_pool = WeaponPool::new(&data.item_pool);
        data.emblem_pool.emblem_data.iter().zip(types_non_rand.iter()).for_each(|(data, ty)| {
            randomize_by_weapon_rand_type(&mut self.random_non_engage_atk, data, &mut weapon_pool, ty.clone());
        });
        let mut weapon_pool = WeaponPool::new(&data.item_pool);
        data.emblem_pool.emblem_data.iter().zip(types_rand.iter()).enumerate().for_each(|(i, (data, ty))|{
            if i == 9 && *ty == EngageRandoSet::MustBow {
                self.byleth_bow = true;
                let rng = DVCVariables::create_hash_rng(data.hash, 2);
                data.level_data[0].style_item.iter().enumerate().for_each(|item| {
                    if item.0 % 3 == 0 && *item.1 != 0 {
                        if !self.random_engage_atk.contains_key(&item.1) {
                            if let Some(h) = weapon_pool.get_item(rng, true) {
                                self.random_engage_atk.insert(*item.1, h);
                            }
                        }
                    }
                    else if *item.1 != 0 {
                        if !self.random_engage_atk.contains_key(&item.1) {
                            if let Some(h) = weapon_pool.get_bow(rng) { self.random_engage_atk.insert(*item.1, h); }
                        }
                    }
                });
            }
            else {
                randomize_by_weapon_rand_type(&mut self.random_engage_atk, data, &mut weapon_pool, ty.clone());
            }
        });
        // Replacement for Enemy Versions
        let mut add_enemy: Vec<(i32, i32)> = vec![];
        self.random_engage_atk.iter().for_each(|(item, replacement)| {
            let original_item_iid = ItemData::try_get_from_hash(*item).get_iid().to_rust_string();
            data.item_pool.engage_items.enemy.iter()
                .filter(|x| x.0.contains(original_item_iid.as_str()))
                .for_each(|x| { add_enemy.push( ( x.1, *replacement) ); });
        });
        add_enemy.into_iter()
            .for_each(|(enemy_item, replacement)|{self.random_engage_atk.insert(enemy_item, replacement); });

        let mut add_enemy: Vec<(i32, i32)> = vec![];
        add_enemy.clear();
        self.random_non_engage_atk.iter().for_each(|(item, replacement)|{
            let original_item_iid = ItemData::try_get_from_hash(*item).get_iid().to_rust_string();
            data.item_pool.engage_items.enemy.iter()
                .filter(|x| x.0.contains(original_item_iid.as_str()))
                .for_each(|x| { add_enemy.push( ( x.1, *replacement) ); });
        });
        add_enemy.into_iter()
            .for_each(|(enemy_item, replacement)|{self.random_engage_atk.insert(enemy_item, replacement); });
        
    }
    pub fn get_replacement(&self, hash: i32) -> ItemData {
        if DVCFlags::EngageWeapons.get_value(){
            if DVCFlags::EngageAttacks.get_value() { self.random_engage_atk.get(&hash).map(|v| ItemData::try_get_from_hash(*v)) }
            else { self.random_non_engage_atk.get(&hash).map(|v| ItemData::try_get_from_hash(*v)) }
                .unwrap_or(ItemData::try_get_from_hash(hash))
        }
        else { ItemData::try_get_from_hash(hash) }
    }
    pub fn commit(&self, data: &GameData) {
        let engage_atk_random = DVCFlags::EngageAttacks.get_value();
        data.emblem_pool.emblem_data.iter().for_each(|data| { data.reset_weapons(); });
        data.reset_engage_atk_mask();
        if !DVCFlags::EngageWeapons.get_value() || !DVCFlags::RandomEnable.get_value() {
            if engage_atk_random {
                data.emblem_pool.emblem_data.iter().for_each(|x|{
                    let mut mask = 0;
                    x.level_data[0].style_item.iter().for_each(|item|{
                        mask |= to_opt(ItemData::try_get_from_hash(*item)).map(|i| 1 << i.get_kind().value).unwrap_or(0);
                    });
                    mask &= 1023;
                    if let Some(engage_atk) = x.get_engage_attack(){
                        let v = engage_atk.get_weapon_prohibit().m_value();
                        if v != 0 {
                            engage_atk.get_weapon_prohibit().set_m_value(v & !mask);
                            engage_atk.m_style_skills().iter().for_each(|skill|{ skill.get_weapon_prohibit().set_m_value(v & !mask); });
                        }
                    }
                    if let Some(engage_atk) = x.get_link_engage_attack(){
                        let v = engage_atk.get_weapon_prohibit().m_value();
                        if v != 0 {
                            engage_atk.get_weapon_prohibit().set_m_value(v & !mask);
                            engage_atk.m_style_skills().iter().for_each(|skill|{ skill.get_weapon_prohibit().set_m_value(v & !mask); });
                        }
                    }
                });
            }
            else {
                data.skill_pool.engage_attacks.iter().map(|x| (SkillData::try_get_from_hash(x.0), x.1)).for_each(|(x, y)| {
                    if !x.is_null() {
                        x.get_weapon_prohibit().set_m_value(y);
                        x.m_style_skills().iter().for_each(|s|{ s.get_weapon_prohibit().set_m_value(y); });
                    }
                });
            }
        }
        else {
            let mut new_mask: Vec<i32> = vec![];
            for x in 0..data.emblem_pool.emblem_data.len() {
                let mut mask = 0;
                if let Some(levels) = data.emblem_pool.emblem_data[x].get_level_data(){
                    if x == 9 && self.byleth_bow {
                        let style = levels.get(0).get_style_engage_items();
                        let bow = self.get_replacement(style.get_item(0).get(1).hash());
                        levels.iter().for_each(|l|{
                            let styles_item = l.get_style_engage_items();
                            for i in 0..9 {
                                let s = styles_item.get_item(i);
                                let items: Vec<ItemData> = s.iter().map(|i| self.get_replacement(i.hash())).collect();
                                s.clear();
                                s.add(bow);
                                if items.len() >= 2 { s.add(items[0]); }
                                if items.len() == 3 { s.add(items[2]); }
                            }
                        });
                    }
                    else {
                        levels.iter().for_each(|l|{
                            let styles_item = l.get_style_engage_items();
                            for i in 0..9 {
                                let s = styles_item.get_item(i);
                                let items: Vec<ItemData> = s.iter().map(|i| self.get_replacement(i.hash())).collect();
                                s.clear();
                                items.iter()
                                    .for_each(|item|{
                                        let k = item.get_kind().value;
                                        if k > 0 && k < 10 { mask |= 1 << k; }
                                        s.add(*item)
                                    });
                            }
                        });
                    }
                }
                new_mask.push(mask & 1023);
            }
            data.emblem_pool.emblem_data.iter().zip(new_mask.iter())
                .for_each(|(god, mask)| {
                    if let Some(engage_atk) = god.get_engage_attack() {
                        let v = engage_atk.get_weapon_prohibit().m_value();
                        if v != 0 {
                            let new_mask = v & !mask;
                            engage_atk.get_weapon_prohibit().set_m_value(new_mask);
                            engage_atk.m_style_skills().iter().for_each(|skill| { skill.get_weapon_prohibit().set_m_value(new_mask); });
                        }
                    }
                    god.get_data().get_flag().clear(16);
                });
            if let Some(echo) = to_opt(SkillData::get("SID_重唱".into())) {
                echo.m_style_skills().iter().for_each(|skill| { skill.get_weapon_prohibit().set_m_value(0); });
            }
            Patch::in_text(0x01dee3a8).bytes(&[0x22, 0x00, 0x80, 0x52]).unwrap();
        }
    }
}
pub struct WeaponPool {
    pub non_bows: Vec<(i32, bool)>,
    pub bows: Vec<i32>,
}
impl WeaponPool {
    pub fn new(pool: &ItemPool) -> Self {
        let mut non_bows: Vec<_> = pool.engage_items.non_weapons.iter().map(|i| (*i, true)).collect();
        non_bows.extend(pool.engage_items.weapons.iter().map(|i| (*i, false)));
        let bows = pool.engage_items.bows.clone();
        Self { non_bows, bows }

    }
    pub fn get_bow(&mut self, rng: Random_2) -> Option<i32> { self.bows.get_remove(rng) }
    pub fn get_item(&mut self, rng: Random_2, include_non_weapons: bool) -> Option<i32> {
        if include_non_weapons && rng.get_value_2(3) == 0 {
            if let Some(item) = self.non_bows.get_remove_filter(rng, |f| f.1) { return Some(item.0); }
        }
        if !include_non_weapons {
            if let Some(item) = self.non_bows.get_remove_filter(rng, |f| !f.1) { return Some(item.0); }
        }
        self.non_bows.get_remove(rng).map(|item| item.0)
    }
}
fn randomize_by_weapon_rand_type(map: &mut HashMap<i32, i32>, data: &EmblemData, pool: &mut WeaponPool, ty: EngageRandoSet) {
    let rng = DVCVariables::create_hash_rng(data.hash, 2);
    match ty {
        EngageRandoSet::MustBow => {
            data.level_data[0].style_item.iter().enumerate().filter(|(x, i)| x % 3 != 1 && **i != 0).for_each(|item| {
                if !map.contains_key(&item.1) {
                    if let Some(h) = pool.get_bow(rng) { map.insert(*item.1, h); }
                }
            });
            data.level_data[0].style_item.iter().enumerate().filter(|(x, i)| x % 3 == 1 && **i != 0).for_each(|item| {
                if !map.contains_key(&item.1){
                    if let Some(h) = pool.get_item(rng, true){ map.insert(*item.1, h); }
                }
            });
        }
        EngageRandoSet::MustWeapon => {
            let non_weapon = rng.get_value_2(2) as usize + 1;
            data.level_data[0].style_item.iter().enumerate().filter(|(x, i)| x % 3 != non_weapon && **i != 0).for_each(|item| {
                if !map.contains_key(&item.1) {
                    if let Some(h) = pool.get_item(rng, false){ map.insert(*item.1, h); }
                }
            });
            data.level_data[0].style_item.iter().enumerate().filter(|(x, i)| x % 3 == non_weapon && **i != 0).for_each(|item| {
                if !map.contains_key(&item.1) {
                    if let Some(h) = pool.get_item(rng, true) { map.insert(*item.1, h); }
                }
            });
        }
        _ => {
            data.level_data[0].style_item.iter().enumerate().for_each(|item| {
                if !map.contains_key(&item.1) && *item.1 != 0 {
                    if let Some(h) = pool.get_item(rng, true) { map.insert(*item.1, h); }
                }
            });
        }
    }
}