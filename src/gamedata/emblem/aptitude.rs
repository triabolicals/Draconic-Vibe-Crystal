use super::*;
use outfit_core::Randomizer;

pub struct EmblemAptitudeRandomizer { pub apts: Vec<[u8; 8]> }

impl EmblemAptitudeRandomizer {
    pub fn new(n_emblems: usize) -> Self { Self { apts: vec![[0; 8]; n_emblems], } }
    pub fn randomize(&mut self) {
        let mut count = 0;
        let rng = DVCVariables::get_rng();
        self.apts.iter_mut().for_each(|apt| {
            let mut x: Vec<u8> = (1..9).collect();
            for z in 0..8 { apt[z] = x.get_remove(rng).unwrap(); }
            count += 1;
        });
    }
    pub fn commit(&self, gdata: &GameData) {
        let mode = DVCVariable::EmblemWepProf.get_value();
        gdata.emblem_pool.emblem_data.iter().for_each(|e| {e.reset_weapon_prof(); });
        if mode == 1 {
            gdata.emblem_pool.emblem_data.iter().zip(self.apts.iter()).for_each(|(g, apt)| {
                GodGrowthData::try_get_from_god_data(g.get_data()).iter().for_each(|l| {
                    let old_apt = l.get_aptitude().m_value();
                    if old_apt != 0 {
                        let mut new_mask = 0;
                        for x in 0..8 { if old_apt & (2 << x) != 0 { new_mask |= 1 << apt[x]; } }
                        l.get_aptitude().set_value(new_mask);
                    }
                });
                let (found, list) = GodGrowthData::s_level_lists().try_get_value(g.get_data().get_grow_table());
                if found && !list.is_null() {
                    list.iter().for_each(|l| {
                        let old_apt = l.get_aptitude().m_value();
                        if old_apt != 0 {
                            let mut new_mask = 0;
                            for x in 0..8 { if old_apt & (2 << x) != 0 { new_mask |= 1 << apt[x]; } }
                            l.get_aptitude().set_value(new_mask);
                        }
                    });
                }
            });
        }
        else if mode == 2 {
            gdata.emblem_pool.emblem_data.iter().map(|d| d.get_data()).for_each(|god|{
                GodGrowthData::try_get_from_god_data(god).iter().for_each(|l| { l.get_aptitude().set_value(0); });
                let (found, list) = GodGrowthData::s_level_lists().try_get_value(god.get_grow_table());
                if found && !list.is_null() {
                    list.iter().for_each(|l| { l.get_aptitude().set_value(0); });
                }
            });
        }
    }
}