use super::*;
use outfit_core::Randomizer;
use skyline::patching::Patch;
use crate::gamedata::{EmblemPool, EngageAtk, GameData};

#[derive(Clone)]
pub struct EngageAttackRandomizer { pub atks: Vec<EngageAtk>, }
impl EngageAttackRandomizer {
    pub fn new(n_emblems: usize) -> Self { Self { atks: vec![EngageAtk::default(); n_emblems]} }
    pub fn randomize(&mut self, data: &GameData) {
        let emblem_list: Vec<_> = data.emblem_pool.emblem_data.iter().map(|d| d.get_data()).collect();
        let rng = Random_2::new_2(3*DVCVariables::get_seed() as u32);
        let engage_atks = &data.skill_pool.engage_attacks;
        let mut engage_atk_pool: Vec<_> = engage_atks.iter().collect();
        let mut available_emblem_list: Vec<usize> = (0..emblem_list.len()).collect();
        let linked_engage_atk: Vec<i32> = engage_atks.iter().map(|x| x.0 ).collect();
        let n_emblems = available_emblem_list.len();

        // Remove Emblem Alear from Available Engage Attack Links
        available_emblem_list.remove(19);
        for x in 0..n_emblems {
            if let Some(engage_atk) = engage_atk_pool.get_remove(rng) { self.atks[x].engage_atk = engage_atk.0; }
            if x != 19 { if let Some(linked) = available_emblem_list.get_remove(rng) { self.atks[x].linked_emblem = linked as i32; } }
            loop {
                if let Some(linked) = linked_engage_atk.get_random_element(rng).filter(|v| **v != self.atks[x].engage_atk){
                    self.atks[x].linked_engage_atk = *linked;
                    break;
                }
            }
        }
    }
    pub fn reset(&self, data: &GameData) {
        data.emblem_pool.emblem_persons.iter().for_each(|p|{ p.reset_engage_skill();});
        data.emblem_pool.emblem_data.iter().for_each(|x| {
            let god = GodData::try_get_from_hash(x.hash);
            if x.link_engage_atk == 0 { god.get_change_data().iter().for_each(|c| { c.set_engage_attack_link(Il2CppString::null()); }) }
            else {
                let linked_atk = SkillData::try_get_from_hash(x.link_engage_atk);
                god.get_change_data().iter().for_each(|c| { c.set_engage_attack_link(linked_atk.get_sid()); })
            }
            if x.engage_atk == 0 { god.get_change_data().iter().for_each(|c| { c.set_engage_attack(Il2CppString::null()); }) }
            else {
                let atk = SkillData::try_get_from_hash(x.engage_atk);
                god.get_change_data().iter().for_each(|c| { c.set_engage_attack(atk.get_sid()); });
            }
        });
        data.emblem_pool.emblem_data.iter().for_each(|x| {
            let data = x.get_data();
            if let Some(opp) = x.opp_version() {
                opp.set_engage_attack(data.get_engage_attack());
                opp.set_engage_attack_link(data.get_engage_attack_link());
            }
        });
    }
    pub fn commit(&self, data: &GameData) {
        if DVCFlags::EngageAttacks.get_value() {
            Patch::in_text(0x01c77620).bytes(&[0xc0, 0x03, 0x5f, 0xd6]).unwrap();  // EngageSummon Patch
            GameData::get().emblem_pool.emblem_data.iter()
                .zip(self.atks.iter())
                .for_each(|(data, atk)|{
                    let god = data.get_data();
                    let engage_atk = SkillData::try_get_from_hash(atk.engage_atk);
                    let linked_engage_atk = SkillData::try_get_from_hash(atk.linked_engage_atk);
                    god.get_change_data().iter().for_each(|c| {
                        c.set_engage_attack(engage_atk.get_sid());
                        c.set_engage_attack_link(linked_engage_atk.get_sid());
                    });
                    if let Some(opp) = data.opp_version() {
                        opp.set_engage_attack(god.get_engage_attack());
                        opp.set_engage_attack_link(god.get_engage_attack_link());
                        opp.get_change_data().iter().for_each(|c| {
                            c.set_engage_attack(god.get_engage_attack());
                            c.set_engage_attack_link(god.get_engage_attack_link());
                        });
                    }
            });
            data.emblem_pool.emblem_persons.iter()
                .filter(|x| x.engage_atk.is_some() )
                .map(|p| (p.emblem_index, p.get_person(), p.is_paralogue()))
                .for_each(|(i, p, _custom)| {
                    if let Some(emblem) = EmblemPool::get_paralogue_custom_emblem(p) { p.set_engage_skill(SkillData::get(emblem.get_engage_attack())); } 
                    else if let Some(engage) = self.atks.get(i) { p.set_engage_skill(SkillData::try_get_2(engage.engage_atk)); }
                });
        }
        else { self.reset(data); }
    }
}