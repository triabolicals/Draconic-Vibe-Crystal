use engage::app::{cookdata::*, reliancedata::*, structdictionary_1::*, relianceexpdata::*, HubMyRoomData, CapabilitySbyte, Capability};
use serde::{Deserialize, Serialize};
use super::*;

pub struct PersonPool {
    pub playable: Vec<PlayableCharacter>,
    pub enemy_character: Vec<EnemyCharacter>,
    pub hash_to_index: HashMap<i32, i32>,
    pub pids: Vec<(String, String)>,
    init_cook_len: i32,
}
#[allow(unused)]
impl PersonPool {
    pub const PIDS: [&str; 41] = [
        "リュール", "ヴァンドレ", "クラン", "フラン", "アルフレッド", "エーティエ", "ブシュロン", "セリーヌ",
        "クロエ", "ルイ", "ユナカ", "スタルーク", "シトリニカ", "ラピス", "ディアマンド", "アンバー",
        "ジェーデ", "アイビー", "カゲツ", "ゼルコバ", "フォガート", "パンドロ", "ボネ", "ミスティラ",
        "パネトネ", "メリン", "オルテンシア", "セアダス", "ロサード", "ゴルドマリー", "リンデン",
        "ザフィーア", "ヴェイル", "モーヴ", "アンナ", "ジャン", "エル", "ラファール", "セレスティア",
        "グレゴリー", "マデリーン"
    ];
    pub const MPIDS: [&str; 64] = [
        "Lueur", "Vandre", "Clan", "Fram", "Alfred", "Etie", "Boucheron", "Celine",
        "Chloe", "Louis", "Yunaka", "Staluke", "Citrinica", "Lapis", "Diamand", "Umber",
        "Jade", "Ivy", "Kagetsu", "Zelkova", "Fogato", "Pandoro", "Bonet", "Misutira",
        "Panetone", "Merin", "Hortensia", "Seadas", "Rosado", "Goldmary", "Linden", "Saphir",
        "Veyre", "Mauve", "Anna", "Jean", "El", "Rafale", "Selestia", "Gregory",
        "Madeline", "Il", "Sepia", "Gris", "Marron", "Lumiere", "M003_Boss", "M004_Boss",
        "M005_Boss", "M006_Boss", "M013_BossA", "M013_BossB", "Sombre",
        "JeanFather", "S002_Boss","Eve","Morion","Hyacinth", "Sfoglia","AccessoriesShop",
        "BlackSmith","ItemShop","WeaponShop", "JeanMother"
    ];
    pub const VEYRES: [&str; 8] = [
        "ヴェイル_フード_顔出し", // Hooded but with Face
        "ヴェイル_黒_善_角折れ", // Broken Helm
        "ヴェイル_フード", // Hooded no face
        "ヴェイル_包帯",  // Normal
        "ヴェイル_白_悪", // white evil
        "ヴェイル_黒_悪", // black evil
        "ヴェイル_黒_善", // black good
        "M021_ヴェイル",    // Chapter 21 black evil
    ];
    pub const LUEUR: i32 = 276380359;
    pub const VANDRE: i32 = 152765422;
    pub const CLANNE: i32 = 1875144918;
    pub const FRAMME: i32 = 1654010808;
    pub const YUNAKA: i32 = 1172357650;
    pub const SEADALL: i32 = -266109647;
    pub const VEYLE: i32 = 356559395;
    pub const NEL: i32 = -1888964692;
    pub const RAFALE: i32 = 1696364213;
    pub const M002_LUMERA: i32 = 258677212;
    pub const ILLUSORY_DOUBLE: i32 = 1879825845;
    pub const M022_EMBLEMS: [i32; 11] = [
        -342947079, -1034406162, -103820870, 1375879663, -828765385,
        -1684363270, 1459767769, 377323117, -1059834855, -396338173, -1146313975
    ];
    pub const DIVINE_LUEUR: [i32; 3] = [ -936109577, 660489744, -484960500];
    pub fn init() -> Self {
        let mut playable: Vec<_> = Self::PIDS.iter().map(|&p| PlayableCharacter::new(PersonData::get(p.into()))).collect();
        let hashes: HashMap<i32, i32> = playable.iter().enumerate().map(|(i, v)| (v.hash, i as i32)).collect();

        let mut count = 41;
        let cook_list = CookData::get_list();
        let init_cook_len = cook_list.iter().count() as i32;
        RelianceData::get_list().iter().flat_map(|p| to_opt(PersonData::get(p.get_pid())))
            .for_each(|p|{
                if !hashes.contains_key(&p.hash()) && to_opt(p.get_job()).is_some_and(|v| v.get_base().get(10) > 3) && count < 100 {
                    playable.push(PlayableCharacter::new(p));
                    count += 1;
                }
        });
        let mut hash_to_index: HashMap<i32, i32> = playable.iter().enumerate().map(|(i, p)|(p.hash, i as i32)).collect();
        let mut cursor = Cursor::new(include_bytes!("../data/person.bin"));
        let mut buffer: [u8; 5] = [0; 5];
        let mut count = 0;
        let mut enemy_character = vec![];
        while cursor.read_exact(&mut buffer).is_ok() {
            let idx = u8::from_be_bytes(buffer[0..1].try_into().unwrap());
            let hash = i32::from_be_bytes(buffer[1..].try_into().unwrap());
            if !hash_to_index.contains_key(&hash) {
                if let Some(person) = to_opt(PersonData::try_get_from_hash(hash)){
                    hash_to_index.insert(hash, idx as i32);
                    if !hashes.contains_key(&hash) {
                        if idx >= 41 && idx < 45 { enemy_character.push(EnemyCharacter::new(person, idx as i32 - 4)); }
                        else if (person.get_asset_force().value != 0 || idx > 35) && idx < 41 { enemy_character.push(EnemyCharacter::new(person, idx as i32)); }
                        hash_to_index.insert(hash, 100 + idx as i32);
                    }
                }
            }
            count += 1;
        }
        let pids = playable.iter().map(|v|{
            let data = v.get_person_data();
            (data.get_pid().to_rust_string(), data.get_ascii_name().to_rust_string())
        }).collect();
        PersonPool { playable, enemy_character, hash_to_index, pids, init_cook_len }
    }
    pub fn get_appearance_index(person: PersonData) -> Option<i32> {
        let p = Self::get();
        let phash = person.hash();
        let hash = p.enemy_character.iter().find(|v| v.hash == phash)
            .and_then(|p| p.get_enemy_replacement())
            .map(|p| p.hash()).unwrap_or(phash);
        
        Self::get().hash_to_index.get(&hash).cloned()
    }
    pub fn get_person_index(hash: i32) -> Option<i32> { Self::get().hash_to_index.get(&hash).cloned() }

    pub fn get() -> &'static Self { &GameData::get().person_pool }
    pub fn is_playable(person: PersonData) -> bool {
        let hash = person.hash();
        Self::get().playable.iter().any(|p| p.hash == hash)
    }
    pub fn is_enemy(person: PersonData) -> bool {
        let hash = person.hash();
        Self::get().enemy_character.iter().any(|p| p.hash == hash)
    }
    pub fn is_nil(person: PersonData) -> bool { Self::get_person_index(person.hash()).is_some_and(|v| (v % 100) == 41) }
    pub fn get_recruitment_index(&self, person_data: PersonData) -> Option<usize> { self.playable.iter().position(|v| v.hash == person_data.hash()) }
    pub fn get_playable_person_name(idx: i32) -> Il2CppString {
        let p = Self::get();
        if idx < p.playable.len() as i32 { Mess::get(p.playable[idx as usize].get_person_data().get_name()) }
        else { format!("Person #{}", idx).into() }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PlayableCharacter {
    pub hash: i32,
    pub job: i32,
    pub female: bool,
    pub common_skills: Vec<SkillArray_Entity>,
    pub offset: [i8; 9],
    pub cap: [i8; 9],
    pub grow: [u8; 9],
    pub original_apt: i32,
    pub apt: i32,
}

impl PlayableCharacter {
    pub fn new(person: PersonData) -> PlayableCharacter {
        let common_skills = person.get_common_skills().m_list()
            .iter()
            .collect();
        let female = person.get_gender().value == 2;
        let o = person.get_offset_n();
        let l = person.get_limit();
        let g = person.get_grow();
        let mut offset = [0; 9];
        let mut cap = [0; 9];
        let mut grow = [0; 9];
        let original_apt = person.get_aptitude().m_value();
        let apt = person.get_sub_aptitude().m_value();
        for i in 0..9 {
            offset[i] = o.get(i as i32);
            grow[i] = g.get(i as i32) / 5;
            cap[i] = l.get(i as i32);
        }
        PlayableCharacter{ hash: person.hash(), common_skills, female, offset, cap, grow, original_apt, apt, job: person.get_job().hash() }
    }
    pub fn get_person_data(&self) -> PersonData{ PersonData::try_get_from_hash(self.hash) }
    pub fn is_grow_zero(&self) -> bool { self.grow.iter().all(|&v| v == 0) }
    pub fn set(&mut self, unit: Unit, offset: CapabilitySbyte, grow: Capability, limit: CapabilitySbyte) {
        for i in 0..9 {
            self.offset[i] = offset.get(i as i32);
            self.grow[i] = grow.get(i as i32);
            self.cap[i] = limit.get(i as i32);
        }
        self.original_apt = unit.get_original_aptitude().m_value();
        self.apt = unit.get_aptitude().m_value();
    }
}

pub struct EnemyCharacter {
    pub hash: i32,
    pub playable_slot: Option<usize>,
}
impl EnemyCharacter {
    pub fn new(person: PersonData, playable_slot: i32) -> Self {
        let slot = if playable_slot < 41 { Some(playable_slot as usize) } else { None };
        person.get_flag().set_or_clear(true, 512);
        Self { hash: person.hash(), playable_slot: slot} // , common, normal, hard, lunatic }
    }
    pub fn get_data(&self) -> PersonData { PersonData::try_get_from_hash(self.hash) }
}
pub fn change_personal_skill_hash(skill: SkillArray, new_skill_hash: i32) {
    if let Some(new_skill) = to_opt(SkillData::try_get_from_hash(new_skill_hash)){ set_first_non_hidden_index(skill, new_skill.index()); }
}