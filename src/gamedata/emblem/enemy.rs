use super::*;

use engage::app::{ICapabilityBase_1Methods, IStructBase, ItemData_Kinds};
use crate::{gamedata::{EmblemData, EmblemPool}};

pub struct EnemyEmblemData {
    pub emblem_data: EmblemData,
    pub emblem_index: Option<usize>,
    pub original_mid: String,
    pub face: String,
    pub face_dark: String,
    pub female: i8,
    pub good_weapon: ItemData_Kinds,
    pub synchro_stats: [i8; 11],
}

impl EnemyEmblemData {
    pub fn new(god: GodData) -> Self {
        let gid = god.get_gid().to_rust_string().trim_start_matches("GID_").to_string();
        let mut syncho_stats = [0; 11];
        let enhance = god.get_synchro_enhance();
        for x in 0..11 { syncho_stats[x] = enhance.get_item(x as i32); }
        let face = god.get_face_icon_name().to_rust_string();
        let face_dark = god.get_face_icon_name_darkness().to_rust_string();
        let emblem_index = EmblemPool::GIDS.iter().position(|x| gid.contains(*x));
        let original_mid = god.get_mid().to_rust_string();
        Self {
            emblem_data: EmblemData::new(god),
            synchro_stats: syncho_stats,
            emblem_index,
            original_mid,
            face, face_dark,
            female: god.get_female(),
            good_weapon: god.get_good_weapon()
        }
    }
    pub fn get_replacement_god_index(&self) -> Option<(GodData, usize)> { self.get_replacement_source().zip(self.get_replacement_index()) }
    pub fn get_replacement_index(&self) -> Option<usize> {
        self.emblem_index
            .and_then(|emblem_index|EmblemPool::get_replacement_god_3(emblem_index as i32, false))
            .and_then(|v| EmblemPool::get_emblem_index(v.hash()))
            .map(|v| v as usize)
    }
    pub fn get_emblem_data(&self) -> Option<&EmblemData> {
        self.emblem_index.and_then(|i| to_opt(GodData::get(format!("GID_{}", EmblemPool::GIDS[i]).into())))
            .and_then(|g|{
                let hash = g.hash();
                EmblemPool::get().emblem_data.iter().find(|d| d.get_data().hash() == hash)
            })
    }
    pub fn get_replacement_source(&self) -> Option<GodData> {
        self.emblem_index.and_then(|emblem_index|EmblemPool::get_replacement_god_3(emblem_index as i32, false))
    }
    pub fn is_changed(&self) -> bool { self.get_replacement_index() != self.emblem_index }
    pub fn reset(&self) {
        let data = self.emblem_data.get_data();
        data.set_mid(self.original_mid.as_str());
        data.set_face_icon_name(self.face.as_str());
        data.set_face_icon_name_darkness(self.face_dark.as_str());
        data.set_female(self.female);
        data.set_good_weapon(self.good_weapon);
        let enhance = data.get_synchro_enhance();
        for x in 0..11 { enhance.set(x, self.synchro_stats[x as usize]); }
        self.emblem_data.reset_all();
    }
    pub fn update_engage_atk(&self) {
        let enemy = self.emblem_data.get_data();
        if !enemy.get_engage_attack().is_null() {
            if let Some(replacement) = self.get_replacement_source() {
                let src_engage = replacement.get_engage_attack().to_rust_string();
                if src_engage.contains("リンエンゲージ技") { enemy.set_engage_attack("SID_リンエンゲージ技_威力減"); }
                else if src_engage.contains("ベレトエンゲージ技") { enemy.set_engage_attack("SID_ベレトエンゲージ技_闇"); }
                else { enemy.set_engage_attack(replacement.get_engage_attack()); }
            }
        }
    }
}