use outfit_core::Randomizer;
use crate::gamedata::sync::get_highest_priority;
use super::*;

pub struct BondRingData {
    pub hash: i32,
    pub skills: SkillsList,
    pub stats: [i8; 11],
}

impl BondRingData {
    pub fn from_data(ring_data: RingData) -> Self {
        let mut stats = [0; 11];
        let enhance = ring_data.get_enhance();
        for x in 0..11 { stats[x] = enhance.get(x as i32); }
        Self {
            hash: ring_data.hash(), stats,
            skills: SkillsList::from_skill_array(ring_data.get_equip_skills()),
        }
    }
    pub fn reset(&self) {
        let data = RingData::try_get_from_hash(self.hash);
        let enhance = data.get_enhance();
        for x in 0..11 { enhance.set(x,self.stats[x as usize]); }
        self.skills.set_skill_array(data.get_equip_skills());
    }
}

pub fn randomize_bond_ring_skills() {
    let data = GameData::get();
    let random = DVCFlags::RandomEnable.get_value();
    if DVCFlags::Initialized.get_value() || !random { data.bond_ring.iter().for_each(|r| { r.reset(); }); }
    if !random { return; }
    let ring_list = RingData::get_list();
    let ranks = [3, 2, 1, 0];
    let ranks_rate = DVCConfig::get().get_bond_ring_rates();
    let none = ranks_rate.iter().filter(|x| **x > 0).count() == 0;
    if DVCFlags::BondRing.get_value() && !none { 
        let rng_rings = DVCVariables::get_rng();
        ring_list.iter().for_each(|ring| { ring.get_equip_skills().clear(); });
        for y in 0..4 {
            let current_rank = ranks[y as usize];
            let odds = ranks_rate[y as usize];
            if odds == 0 { continue; }
            let mut pool = data.skill_pool.pool.clone();
            ring_list.iter()
                .filter(|ring| ring.get_rank().value == current_rank)
                .for_each(|ring| {
                    let equip_skills = ring.get_equip_skills();
                    let mut skill_count = 0;
                    let mut skill_odds = odds;
                    while rng_rings.get_value_2(100) < skill_odds && skill_count < 4 {
                        if let Some(skill) = pool.get_remove(rng_rings).map(|s| SkillData::try_get_from_hash(s)).map(|s| get_highest_priority(s)) {
                            let highest = get_highest_priority(skill);
                            if highest.get_name().is_null() { continue; }
                            equip_skills.add_2(highest, SkillData_Categorys::ring(), 0);
                            skill_count += 1;
                        } else { break; }  // no more skills
                        skill_odds = (1 / (1 + skill_count + y)) * skill_odds + (10 - y) * current_rank;
                    }
                });
        }
    }
    if DVCFlags::RingStats.get_value() {
        let rng_rings = DVCVariables::get_rng();
        RingData::get_list().iter().for_each(|ring| {
            let enhance = ring.get_enhance();
            for x in 0..11 { enhance.set(x, 0); }
            let mut s = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 10];
            let mut order = vec![];
            if let Some(ss) = s.get_remove(rng_rings) { order.push(ss); } // stat 1
            if let Some(ss) = s.get_remove(rng_rings) { order.push(ss); } // stat 2
            let rank = ring.get_rank().value;
            for _ in 0..rank+1 {
                let count = order.len() as i32 + 1;
                if count >= 5 { break; }
                if rng_rings.get_value_2(count) == 0 {
                    if let Some(ss) = s.get_remove(rng_rings) { order.push(ss); }
                }
            }
            if rng_rings.get_value_2(4) == 0 { order.push(9); }
            order.iter().for_each(|s|{
                let stat =
                    match *s {
                        0|9 => 2 + 2*rng_rings.get_value_2(2+rank),
                        10 => { 1 + if rng_rings.get_value_2(3) == 0 { rank } else { 0 } },
                        _ => 1 + (rank / 2) + rng_rings.get_value_2(2+rank),
                    };
                enhance.set(*s, stat as i8);
            });
        });
    }
}
