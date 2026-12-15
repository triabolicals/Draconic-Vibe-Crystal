use std::collections::HashMap;
use super::*;
use engage::{
    app::{
        IStructBase, IStructData_1Methods,
        GodPool, GodUnit,
        ISingletonClass_1Methods, ISingletonPool_2
    },
    GameVariableManager, Mess,
    List_1Ext,
    system::collections::generic::IDictionary_2Methods,
    prelude::List_1,
};
use unity::system::string::IIl2CppStringMethods;
use crate::{utils::{il2str, to_opt}};
use super::{GameData, SkillsList, enemy::EnemyEmblemData, sync::get_lowest_priority, find_first_non_hidden};

pub mod item;
pub mod engage_attacks;
#[allow(unused)] pub mod sync;
pub mod aptitude;
pub mod enemy;

pub use {
    aptitude::EmblemAptitudeRandomizer,
    engage_attacks::EngageAttackRandomizer,
    sync::{EmblemSkillPool, EmblemSkillRandomizer},
    item::EngageItemRandomizer,
};

pub struct EmblemPool {
    pub recruitment_list: Vec<i32>, // Recruitment Emblems Hashes
    pub emblem_list: Vec<i32>,  // All Playable Emblem Hashes
    pub emblem_data: Vec<EmblemData>,   // Playable GodUnit Emblem Data
    pub emblem_persons: Vec<EmblemPerson>,  // PersonData List based on Emblems
    pub enemy_emblem: Vec<EnemyEmblemData>, // Enemy Only Emblems   
    pub hash_to_index: HashMap<i32, i32>,
}
#[allow(unused)]
impl EmblemPool {
    pub const EMBLEM_HASHES: [i32; 24] = [
        998659272, 1995155639, 1709540132, 462041932,
        -1981217683, 1289051445, -2116658132, -1964439889,
        364445343, 1050116739, 1339715833, -1107657133,
        52812801, 1978213856, -445657450, 1429549728,
        -339120642, 1893352633, 1120993642, 374589614,
        59738509, -1526367221, 2044088482, -682425036
    ];
    pub const OPP_HASHES: [i32; 24] = [
        -290972187, -1706819236, -967412779, 245677761, 217060134, -569084328,
        -1458342067, 133180240, 922269986, -878733386, -599055052, 1694376590,
        -1236936044,  -252721213, -1991069771, -112887011, -807964051, -1152724620,
        -370255229, 214397345, 316849768, -516384636, 2044088482, -2130469913
    ];
    pub const GIDS: [&str; 24] = [
        "マルス", "シグルド", "セリカ", "ミカヤ", "ロイ", "リーフ", "ルキナ", "リン", "アイク",
        "ベレト", "カムイ", "エイリーク", "エーデルガルト", "チキ", "ヘクトル", "ヴェロニカ", "セネリオ",
        "カミラ", "クロム", "リュール", "ディミトリ", "クロード", "ルフレ", "エフラム"
    ];
    pub const MGIDS: [&str; 24] = [
        "Marth", "Siglud", "Celica", "Micaiah", "Roy", "Leaf",
        "Lucina", "Lin", "Ike", "Byleth", "Kamui", "Eirik",
        "Edelgard", "Tiki", "Hector", "Veronica", "Senerio", "Camilla", "Chrom", "Lueur", 
        "Dimitri", "Claude", "Reflet", "Ephraim"
    ];
    pub fn init() -> Self {
        Self::init_dummies();
        let god_list = GodData::get_list();
        let mut emblem_data = vec![];
        let mut emblem_list: Vec<i32> = Vec::new();
        let mut ggids: Vec<String> = Vec::new();
        let mut recruitment_list = vec![];
        Self::GIDS.iter().enumerate().for_each(|(x, gid)|{
            let gid = format!("GID_{}", gid);
            let god = GodData::get(gid.into());
            let ggid = god.get_grow_table().to_rust_string();
            emblem_list.push(god.hash());
            if !ggids.contains(&ggid) {
                ggids.push(ggid);
                emblem_data.push(EmblemData::new(god));
                if !god.is_hero() {recruitment_list.push(god.hash()); }
            }
        });
        let mut hash_to_index: HashMap<i32, i32> = Self::EMBLEM_HASHES.iter().enumerate()
            .chain(Self::OPP_HASHES.iter().enumerate())
            .map(|(i, h)|{ (*h, i as i32) })
            .collect();
        hash_to_index.extend([(-747856593, 20), (1045028725, 21), (1858246364, 23)].into_iter());

        let mut custom_count = 0;
        god_list.iter()
            .filter(|god| god.get_force_type().value == 0 && !god.get_grow_table().is_null() && !Self::GIDS.iter().any(|asset| god.get_gid().to_rust_string().contains(asset)))
            .for_each(|god|{
                let ggid = god.get_grow_table().to_rust_string();
                if GodGrowthData::try_get_from_god_data(god).count() >= 20 && !ggids.contains(&ggid){
                    ggids.push(ggid);
                    custom_count += 1;
                    emblem_list.push(god.hash());
                    emblem_data.push(EmblemData::new(god));
                    recruitment_list.push(god.hash());
                    println!("Custom Emblem #{}: {} [Emblem {}]", custom_count, Mess::get(god.get_mid()), recruitment_list.len());
                }
            });

        let emblem_persons =
            PersonData::get_list().iter()
                .filter(|s| !s.get_job().is_null())
                .filter(|s|{
                    let pid = s.get_pid().to_rust_string();
                    s.get_job().get_jid().to_rust_string().starts_with("JID_紋章士_") && Self::GIDS.iter().any(|g| pid.contains(g))
                })
                .flat_map(|person| {
                    let pid = person.get_pid().to_rust_string();
                    Self::GIDS.iter().position(|&gid| pid.contains(gid)).map(|pos| EmblemPerson::new(person, pos))
                })
                .collect();
        Self {
            recruitment_list, emblem_list, emblem_data, emblem_persons, hash_to_index,
            enemy_emblem: god_list.iter()
                .filter(|x|{
                    let gid = x.get_gid().to_rust_string();
                    !gid.contains("_M026") && (gid.contains("_M0") || gid.contains("_E0"))
                })
                .map(|x| EnemyEmblemData::new(x)).collect(),
        }
    }
    pub fn get() -> &'static Self { &GameData::get().emblem_pool }
    pub fn get_paralogue_by_emblem_index(emblem_index: i32) -> Option<i32> {
        match emblem_index {
            0 => Some(14),
            1 => Some(9),
            2 => Some(13),
            3 => Some(11),
            4 => Some(12),
            5 => Some(10),
            6..12 => Some(emblem_index - 3),
            _ => None,
        }
    }
    pub fn get_god_unlocked_from_paralogue(s_index: i32) -> Option<GodData> {
        if s_index >= 33 && s_index < 45 {
            Self::get_emblem_by_paralogue_index(s_index)
                .and_then(|e|
                    Self::try_get_custom_god_replacement(e)
                        .or_else(|| to_opt(GodData::try_get_from_hash(Self::EMBLEM_HASHES[e as usize])))
                )
        }
        else if s_index >= 51 && s_index < 57 {
            let i = s_index - 38;
            Self::get_replacement_god_3(i, false)
        }
        else { None }
    }
    pub fn try_get_custom_god_replacement(ring_emblem_index: i32) -> Option<GodData> {
        if ring_emblem_index < 12 { EmblemPool::get_replacement_god_3(ring_emblem_index, false).filter(|g| EmblemPool::is_custom(*g)) }
        else { None }
    }
    pub fn get_emblem_by_paralogue_index(s_index: i32) -> Option<i32> {
        let s_index = if s_index >= 33 && s_index < 45 { s_index - 30 } else { s_index };
        match s_index {
            3..9 => Some(s_index + 3),
            9 => Some(1),
            10 => Some(5),
            11 => Some(3),
            12 => Some(4),
            13 => Some(2),
            14 => Some(0),
            _ => None,
        }
    }
    pub fn get_random_opp_emblem() -> Option<GodData> {
        let gods: Vec<_> =
        GodPool::get_instance().m_sort().iter()
            .filter(|u| u.get_force_type().value == 0)
            .flat_map(|v| to_opt(GodData::get(v.get_data().get_main_data().get_gid().to_rust_string().replace("GID_", "GID_相手").into())))
            .filter(|v| GodPool::try_get_2(*v, false).is_null() )
            .collect();
        gods.get_random_element(Random_2::get_game()).cloned()
    }
    pub fn get_appearance_index(hash: i32) -> Option<i32> {
        let pool = Self::get();
        if let Some(pos) = pool.hash_to_index.get(&hash) { Some(*pos) }
        else {
            pool.enemy_emblem.iter()
                .find(|v| v.emblem_data.hash == hash)
                .and_then(|v| v.get_replacement_source()).filter(|v| Self::EMBLEM_HASHES.contains(&v.hash()))
                .and_then(|v| pool.hash_to_index.get(&v.hash()))
                .cloned()
        }
    }
    pub fn get_emblem_index(hash: i32) -> Option<i32> {
        let pool = Self::get();
        pool.enemy_emblem.iter()
            .find(|v| v.emblem_data.hash == hash)
            .and_then(|v| v.get_replacement_source())
            .and_then(|v| pool.hash_to_index.get(&v.hash()))
            .or_else(|| pool.hash_to_index.get(&hash))
            .cloned()
    }
    pub fn get_replacement_god(god_data: GodData, reverse: bool) -> Option<GodData> {
        if god_data.is_null() { None }
        else {
            Self::get()
                .get_recruitment_index(god_data)
                .and_then(|idx|{ Self::get_replacement_god_3(idx as i32, reverse) })
        }
    }
    pub fn get_replacement_god_2(hash: i32, reverse: bool) -> Option<GodData> {
        to_opt(GodData::try_get_from_hash(hash)).and_then(|g| Self::get_replacement_god(g, reverse))
    }
    pub fn get_replacement_god_3(idx: i32, reverse: bool) -> Option<GodData> {
        if idx >= 19 { None }
        else {
            let mut key = if reverse { "G_R2_GID_" } else { "G_R_GID_"}.to_string();
            key.push_str(Self::GIDS[idx as usize]);
            if GameVariableManager::is_exist(key.as_str()) { to_opt(GodData::get(GameVariableManager::get_string(key.as_str()))) }
            else { None }
        }
    }
    pub fn get_replacement_god_unit(idx: i32, reverse: bool) -> Option<GodUnit> {
        Self::get_replacement_god_3(idx, reverse).and_then(|god| to_opt(GodPool::try_get_2(god, true)))
    }
    pub fn get_replacement_god_unit_2(hash: i32, reverse: bool) -> Option<GodUnit> {
        Self::get_replacement_god_2(hash, reverse).and_then(|god| to_opt(GodPool::try_get_2(god, true)))
    }
    pub fn get_replacement_god_unit_3(god: GodData, reverse: bool) -> Option<GodUnit> {
        Self::get_replacement_god(god, reverse).and_then(|god| to_opt(GodPool::try_get_2(god, true)))
    }
    pub fn get_replacement_index(god_data: GodData, reverse: bool) -> Option<i32> {
        Self::get_replacement_god(god_data, reverse)
            .and_then(|g| Self::get().get_recruitment_index(g))
            .map(|v| v as i32)
    }
    pub fn get_replacement_index_2(idx: i32, reverse: bool) -> Option<i32> {
        Self::get_replacement_god_3(idx, reverse)
            .and_then(|g| Self::get().get_recruitment_index(g))
            .map(|v| v as i32)
    }
    pub fn get_recruitment_index(&self, god_data: GodData) -> Option<usize> {
        let hash = god_data.get_main_data().hash();
        self.recruitment_list.iter().position(|x| *x == hash)
    }
    pub fn get_recruitment_gids() -> Vec<String> { Self::get().recruitment_list.iter().map(|&h| GodData::try_get_from_hash(h).get_gid().to_string()).collect() }
    pub fn get_recruitment_names(&self) -> Vec<String> { Self::get().recruitment_list.iter().map(|&h| Mess::get(GodData::try_get_from_hash(h).get_mid()).to_rust_string()).collect() }
    
    pub fn is_enemy_dark(god_data: GodData) -> bool {
        let gid = god_data.get_gid().to_rust_string();
        god_data.get_force_type().value != 0 && !gid.contains("M002") && !gid.contains("相手")
    }
    pub fn get_enemy_replacement(god_data: GodData) -> Option<GodData> {
        Self::get().enemy_emblem.iter().find(|x| x.emblem_data.hash == god_data.hash())
            .and_then(|v| v.get_replacement_source())
    }
    pub fn get_paralogue_custom_emblem(person: PersonData) -> Option<GodData> {
        let pid = person.get_pid().to_rust_string();
        let paralogue = pid.contains("S0");
        Self::GIDS.iter().position(|v| pid.contains(*v)).filter(|v| *v < 12)
            .and_then(|v| Self::get_replacement_god_3(v as i32, false))
            .filter(|&v| Self::is_custom(v) && paralogue)
    }
    pub fn is_custom(god_data: GodData) -> bool {
        let hash = god_data.hash();
        !Self::EMBLEM_HASHES.contains(&hash) && !Self::OPP_HASHES.contains(&hash)
    }
    pub fn reset_all(&self) {
        self.emblem_persons.iter().for_each(|p| { p.reset_for_title(); });
        self.enemy_emblem.iter()
            .for_each(|e|{ 
                e.reset();
                IGodDataMethods::on_build(e.emblem_data.get_data());
        });
        self.emblem_data.iter().for_each(|e|{
            e.reset_weapons();
            e.reset_all_skills();
            e.reset_weapon_prof();
            e.reset_engrave();
        });
    }

    pub fn get_playable_name(idx: i32) -> Il2CppString {
        Self::get().emblem_data.get(idx as usize)
            .map(|v| Mess::get(v.get_data().get_mid()))
            .unwrap_or(format!("Emblem #{}", idx).into())
    }
    pub fn init_dummies() {
        let fields = GodData::class().raw().get_fields();
        let start = fields.iter().position(|f| f.offset > 0x20).unwrap();
        let end = fields.iter().position(|f| f.offset > 0xe0).unwrap();
        let dictionary = StructTemplate_1::<GodData>::s_dictionary();
        [20, 21, 23].into_iter().map(|x| Self::GIDS[x])
            .for_each(|x|{
                let gid = format!("GID_X_{}", x);
                let copy_gid = format!("GID_{}", x);
                let god = GodData::get(copy_gid.into());
                let index = GodData::get_count();
                let new_god = GodData::new();
                new_god.set_index(index);
                new_god.set_gid(gid.as_str());
                new_god.set_key(gid.as_str().into());
                let hash = new_god.get_gid().get_hash_code();
                new_god.set_hash(hash);
                for i in start..end-1 {
                    let size = fields[i+1].offset - fields[i].offset;
                    let offset = fields[i].offset as usize;
                    match size {
                        1 => { unity::field_set_value_at_offset(new_god, offset, unity::field_get_value_at_offset::<u8>(god, offset)) }
                        2|3 => { unity::field_set_value_at_offset(new_god, offset, unity::field_get_value_at_offset::<u16>(god, offset)) }
                        4|5|6|7 => { unity::field_set_value_at_offset(new_god, offset, unity::field_get_value_at_offset::<i32>(god, offset)) }
                        8 => { unity::field_set_value_at_offset(new_god, offset, unity::field_get_value_at_offset::<u64>(god, offset)) }
                        _ => {}
                    }
                }
                new_god.set_mid(god.get_mid());
                new_god.set_help(god.get_help());
                new_god.set_nickname(god.get_nickname());
                new_god.set_face_icon_name(god.get_face_icon_name());
                new_god.set_asset_id(god.get_asset_id());
                new_god.set_ascii_name(god.get_ascii_name());
                new_god.set_link_gid(Il2CppString::null());
                new_god.set_engage_attack(Il2CppString::null());
                new_god.set_engage_attack_link(Il2CppString::null());
                new_god.set_link(Il2CppString::null());
                new_god.set_gbid(Il2CppString::null());
                new_god.set_grow_table(Il2CppString::null());
                new_god.set_engage_count(7);
                new_god.set_female(0);
                new_god.set_flag(GodData_FlagField::new(0));
                dictionary.add_2(gid.as_str().into(), index, hash);
                GodData::get_list().add(new_god);
            });
    }
    pub fn setup_enemy_dummies(){
        let chapter_index = DVCVariables::get_chapter_index();
        let mut emblems = vec![];
        match chapter_index {
            2 => { emblems.push(1); }
            7 => { emblems.push(6); }
            8 => { emblems.push(5); }
            11|10 => {
                emblems.push(7);
                emblems.push(9);
            }
            14 => { emblems.push(9); }
            17 => { emblems = vec![0, 1, 2, 3, 4, 5]; }
            19 => { emblems = vec![3, 4]; }
            20 => { emblems.push(2); }
            21|24 => { emblems.push(0); }
            61 => { emblems.push(13); }
            62 => { emblems.push(14); }
            63 => { emblems.push(15); }
            64 => {
                emblems.push(16);
                emblems.push(17);
            }
            65 => {
                emblems.push(15);
                emblems.push(18);
            }
            66 => { emblems = vec![12, 13, 14, 15, 16, 17, 18] }
            _ => {}
        }
        if emblems.is_empty() { return; }
        let prefix =
            if chapter_index <= 2 { "M002_".to_string() }
            else if chapter_index < 30 { format!("M{:03}_敵", chapter_index) }
            else { format!("E00{}_敵", chapter_index - 60) };

        emblems.iter().for_each(|x|{
            let gid = format!("GID_{}{}", prefix, Self::GIDS[*x as usize]);
            if *x == 12 && EmblemPool::get_replacement_index_2(*x, false).is_some_and(|x| x != 12){
                if let Some(enemy_god) = to_opt(GodData::get(gid.as_str().into())){
                    let change = Array::<GodData>::from_slice(&[enemy_god]).unwrap();
                    enemy_god.set_change_data(change);
                    enemy_god.set_change_index(0);
                }
            }
            else if let Some((replacement, enemy_god)) = EmblemPool::get_replacement_index_2(*x, false)
                .filter(|&n| (n == 11 || n == 12 ) && *x != n)
                .zip(to_opt(GodData::get(gid.as_str().into())))
            {
                if replacement == 11 {
                    let x_ephraim =  GodData::get("GID_X_エフラム".into());
                    Self::copy_for_dummy(x_ephraim, enemy_god);
                    let change = Array::<GodData>::from_slice(&[enemy_god, x_ephraim]).unwrap();
                    enemy_god.set_change_data(change);
                    enemy_god.set_change_index(0);
                    x_ephraim.set_change_data(change);
                    x_ephraim.set_change_index(1);
                }
                else {
                    let x_dimitri = GodData::get("GID_X_ディミトリ".into());
                    let x_claude = GodData::get("GID_X_エフラム".into());
                    Self::copy_for_dummy(x_dimitri, enemy_god);
                    Self::copy_for_dummy(x_claude, enemy_god);
                    let change = Array::<GodData>::from_slice(&[enemy_god, x_dimitri, x_claude]).unwrap();
                    enemy_god.set_change_data(change);
                    enemy_god.set_change_index(0);
                    x_dimitri.set_change_data(change);
                    x_dimitri.set_change_index(1);
                    x_claude.set_change_data(change);
                    x_claude.set_change_index(2);
                }
            }
        });
    }
    fn copy_for_dummy(dummy_god: GodData, src: GodData) {
        dummy_god.set_level(src.get_level());
        dummy_god.set_engage_count(src.get_engage_count());
        dummy_god.set_engage_attack_rampage(src.get_engage_attack_rampage());
        dummy_god.set_engage_attack(src.get_engage_attack());
        dummy_god.get_flag().set_m_value(src.get_flag().m_value());
        dummy_god.set_gbid(src.get_gbid());
        dummy_god.set_grow_table(src.get_grow_table());
        dummy_god.set_force_type(src.get_force_type());
        dummy_god.set_main_data(src);
    }
}
pub struct EmblemData {
    pub hash: i32,
    pub engage_atk: i32,
    pub link_engage_atk: i32,
    pub engage_skill_index: Option<i32>,
    pub opp_hash: Option<i32>,
    pub engrave_stats: [i8; 6],
    pub link_gid: Option<String>,
    pub level_data: Vec<EmblemLevelData>,
    pub growth_apt: Vec<i32>,
    pub syncs: Vec<i32>,
    pub flag: i32,
}

#[derive(Default, Clone)]
pub struct EngageAtk {
    pub engage_atk: i32,
    pub linked_engage_atk: i32,
    pub linked_emblem: i32,
}

pub struct EmblemLevelData {
    pub engage_skills: SkillsList,
    pub engaged_skills: SkillsList,
    pub sync_skills: SkillsList,
    pub apt: i32,
    pub style_item: [i32; 27],
}
pub struct EmblemPerson {
    pub emblem_index: usize,
    pub hash: i32,
    pub engage_atk: Option<i32>,
    pub common_skill: SkillsList,
    pub normal_skill: SkillsList,
    pub hard_skill: SkillsList,
    pub maddening_skill: SkillsList,
}

impl EmblemData {
    pub fn new(god_data: GodData) -> Self {
        let engage_atk = to_opt(god_data.get_engage_attack()).map(|sid| SkillData::get(sid)).map(|k| k.hash()).unwrap_or(0);
        let link_engage_atk = to_opt(god_data.get_engage_attack_link()).map(|sid| SkillData::get(sid)).map(|k| k.hash()).unwrap_or(0);
        let mut engrave_stats = [0; 6];
        engrave_stats[0] = god_data.get_engrave_power();
        engrave_stats[1] = god_data.get_engrave_hit();
        engrave_stats[2] = god_data.get_engrave_avoid();
        engrave_stats[3] = god_data.get_engrave_critical();
        engrave_stats[4] = god_data.get_engrave_secure();
        engrave_stats[5] = god_data.get_engrave_weight();
        let (found, levels) = GodGrowthData::s_level_lists().try_get_value(god_data.get_grow_table());
        let level_data;
        if found && !levels.is_null() {
            level_data =
            levels.iter().map(|level|{
                let mut style_item = [0; 27];
                level.get_style_engage_items().m_items().iter()
                    .enumerate()
                    .for_each(|(style, style_items)|{
                        style_items.iter().enumerate().for_each(|(slot, item)|{ style_item[3*style + slot] = item.hash(); })
                    });
                EmblemLevelData {
                    engaged_skills: SkillsList::from_skill_array(level.get_engaged_skills()),
                    sync_skills:  SkillsList::from_skill_array(level.get_synchro_skills()),
                    engage_skills: SkillsList::from_skill_array(level.get_engage_skills()),
                    apt: level.get_aptitude().m_value(),
                    style_item,
                }
            }).collect();
        }
        else { level_data = vec![]; }
        let growth_apt = GodGrowthData::try_get_from_god_data(god_data).iter().map(|g| g.get_aptitude().m_value()).collect::<Vec<_>>();

        let syncs =
            get_level_data(god_data).map(|v|{
                v.get(0).get_synchro_skills().m_list().iter().map(|e| SkillData::try_get_2( (e.value & 0xFFF) as i32))
                    .filter(|s| s.get_flag().value & 1 == 0)
                    .map(|s| get_lowest_priority(s))
                    .map(|s| s.hash())
                    .collect()
            }).unwrap_or_default();

        let engage_skill_index = get_level_data(god_data)
            .and_then(|v|{ find_first_non_hidden(v.get(0).get_engage_skills()).map(|v| v.index()) });
        let opp_hash = to_opt(GodData::get(god_data.get_gid().to_rust_string().replace("GID_", "GID_相手").into())).map(|v| v.hash());
        Self {
            opp_hash,
            growth_apt, syncs,
            link_gid: il2str(god_data.get_link_gid()),
            hash: god_data.get_main_data().hash(),
            engage_skill_index,
            engage_atk, link_engage_atk, engrave_stats, level_data,
            flag: god_data.get_flag().m_value(),
        }
    }
    pub fn get_engage_attack(&self) -> Option<SkillData> { to_opt(SkillData::try_get_from_hash(self.engage_atk)) }
    pub fn get_link_engage_attack(&self) -> Option<SkillData> { to_opt(SkillData::try_get_from_hash(self.link_engage_atk)) }
    pub fn get_level_data(&self) -> Option<List_1<GodGrowthData_LevelData>> { get_level_data(self.get_data()) }
    pub fn get_data(&self) -> GodData { GodData::try_get_from_hash(self.hash) }
    // pub fn get_engage_skill(&self) -> Option<SkillData> { self.engage_skill_index.map(|i|SkillData::try_get_2(i)) }
    pub fn reset_weapons(&self) {
        if let Some(list) = get_level_data(self.get_data()) {
            list.iter().zip(self.level_data.iter())
                .for_each(|(level_data, growth_data)| {
                    let items = &growth_data.style_item;
                    level_data.get_style_engage_items().m_items().iter().enumerate()
                        .for_each(|(i, s)|{
                            s.clear();
                            for x in i*3..(i+1)*3 { if items[x] != 0 { s.add(ItemData::try_get_from_hash(items[x])); } }
                        });
                });
        }
        self.get_data().get_flag().set_m_value(self.flag);
    }
    pub fn reset_stats(&self, gdata: &GameData) {
        if let Some(list) = get_level_data(self.get_data()) {
            list.iter().zip(self.level_data.iter()).for_each(|(level_data, growth_data)| {
                level_data.get_synchro_skills().m_list().iter().zip(growth_data.sync_skills.list.iter()).filter(|(s, _)| gdata.skill_pool.is_emblem_stat_boost(*s))
                    .for_each(|(mut s, _)| {
                        let index = s.clone().get_index();
                        s.set_index(index);
                    });
                level_data.get_engaged_skills().m_list().iter().zip(growth_data.engaged_skills.list.iter()).filter(|(s, _)| gdata.skill_pool.is_emblem_stat_boost(*s))
                    .for_each(|(mut s, _)| {
                        let index = s.clone().get_index();
                        s.set_index(index);
                    })
            })
        }
    }
    pub fn reset_all_skills(&self) {
        if let Some(list) = get_level_data(self.get_data()) {
            list.iter().zip(self.level_data.iter()).for_each(|(level_data, growth_data)| {
                growth_data.sync_skills.set_skill_array(level_data.get_synchro_skills());
                growth_data.engaged_skills.set_skill_array(level_data.get_engaged_skills());
                growth_data.engage_skills.set_skill_array(level_data.get_engage_skills());
            })
        }
    }
    pub fn reset_weapon_prof(&self) {
        if let Some(list) = get_level_data(self.get_data()) {
            list.iter().zip(self.level_data.iter()).for_each(|(level_data, growth_data)| {
                level_data.get_aptitude().set_m_value(growth_data.apt);
            })
        }
        GodGrowthData::try_get_from_god_data(self.get_data()).iter().zip(self.growth_apt.iter())
            .for_each(|(grow, apt)|{ grow.get_aptitude().set_m_value(*apt); });
    }
    pub fn reset_engrave(&self) {
        let god_data = self.get_data();
        god_data.set_engrave_power(self.engrave_stats[0]);
        god_data.set_engrave_hit(self.engrave_stats[1]);
        god_data.set_engrave_avoid(self.engrave_stats[2]);
        god_data.set_engrave_critical(self.engrave_stats[3]);
        god_data.set_engrave_secure(self.engrave_stats[4]);
        god_data.set_engrave_weight(self.engrave_stats[5]);
    }
    pub fn reset_all(&self) {
        self.reset_engrave();
        self.reset_weapon_prof();
        self.reset_all_skills();
        let data = self.get_data();
        let opp_data = self.opp_version();
        if let Some(linked) = self.link_gid.as_ref() { data.set_link_gid(linked.as_str()); }
        else { data.set_link_gid(Il2CppString::null()) }

        if let Some(engage_atk) = to_opt(SkillData::try_get_from_hash(self.engage_atk)) {
            data.set_engage_attack(engage_atk.get_sid());
            if let Some(opp) = opp_data.as_ref() { opp.set_engage_attack(engage_atk.get_sid()) }
        }
        else {
            data.set_engage_attack(Il2CppString::null());
            if let Some(opp) = opp_data.as_ref() { opp.set_engage_attack(Il2CppString::null()); }
        }
        if let Some(engage_atk) = to_opt(SkillData::try_get_from_hash(self.link_engage_atk)) {
            data.set_engage_attack_link(engage_atk.get_sid());
            if let Some(opp) = opp_data.as_ref() { opp.set_engage_attack_link(engage_atk.get_sid()) }
        }
        else {
            data.set_engage_attack_link(Il2CppString::null());
            if let Some(opp) = opp_data.as_ref() { opp.set_engage_attack_link(Il2CppString::null()); }
        }
    }
    pub fn opp_version(&self) -> Option<GodData> { self.opp_hash.map(|h| GodData::try_get_from_hash(h)) }
}

impl EmblemPerson {
    pub fn new(person: PersonData, index: usize) -> Self {
        Self {
            emblem_index: index,
            hash: person.hash(),
            normal_skill: SkillsList::from_skill_array(person.get_normal_skills()),
            common_skill: SkillsList::from_skill_array(person.get_common_skills()),
            hard_skill: SkillsList::from_skill_array(person.get_hard_skills()),
            maddening_skill: SkillsList::from_skill_array(person.get_lunatic_skills()),
            engage_atk: to_opt(person.get_engage_skill()).map(|x| x.hash()),
        }
    }
    pub fn reset_for_title(&self) {
        let person = self.get_person();
        self.common_skill.set_skill_array(person.get_common_skills());
        self.normal_skill.set_skill_array(person.get_normal_skills());
        self.hard_skill.set_skill_array(person.get_hard_skills());
        self.maddening_skill.set_skill_array(person.get_lunatic_skills());
        if let Some(engage_attack) = self.engage_atk.map(|s| SkillData::try_get_from_hash(s)){ person.set_engage_skill(engage_attack); }
        else { person.set_engage_skill(SkillData::null()); }
    }
    pub fn update_with_god(&self, god: GodData) {
        let person = self.get_person();
            if let Some(level_data) = get_level_data(god).map(|l| l.get(0)){
                let common = person.get_common_skills();
                let normal = person.get_normal_skills();
                let hard = person.get_hard_skills();
                let maddening = person.get_lunatic_skills();
                common.clear();
                normal.clear();
                hard.clear();
                maddening.clear();
                if let Some(engage) = find_first_non_hidden(level_data.get_engage_skills()) {
                    common.add_2(engage, SkillData_Categorys::private(), 0);
                    normal.add_2(engage, SkillData_Categorys::private(), 0);
                    hard.add_2(engage, SkillData_Categorys::private(), 0);
                    maddening.add_2(engage, SkillData_Categorys::private(), 0);
                }
                level_data.get_engaged_skills().m_list().iter()
                    .map(|v| v.value as i32 & 0xFFF)
                    .flat_map(|i| to_opt(SkillData::try_get_2(i)))
                    .filter(|i| EmblemSkillPool::can_replace_sync(*i))
                    .for_each(|skill| {
                        common.add_2(skill, SkillData_Categorys::private(), 0);
                        normal.add_2(skill, SkillData_Categorys::private(), 0);
                        hard.add_2(skill, SkillData_Categorys::private(), 0);
                        maddening.add_2(skill, SkillData_Categorys::private(), 0);
                    });
                common.add("SID_命中回避－１０", SkillData_Categorys::private(), 0);
                maddening.add("SID_ブレイク無効", SkillData_Categorys::private(), 0);
                if let Some(engage_attack) = to_opt(god.get_engage_attack()).and_then(|sid| to_opt(SkillData::get(sid))){
                    person.set_engage_skill(engage_attack);
                }
        }
    }
    pub fn reset_skill(&self){
        let person = PersonData::try_get_from_hash(self.hash);
        if let Some(god) = EmblemPool::get_paralogue_custom_emblem(person){ self.update_with_god(god); }
        else {
            self.common_skill.set_skill_array(person.get_common_skills());
            self.normal_skill.set_skill_array(person.get_normal_skills());
            self.hard_skill.set_skill_array(person.get_hard_skills());
            self.maddening_skill.set_skill_array(person.get_lunatic_skills());
            if let Some(engage_attack) = self.engage_atk.map(|s| SkillData::try_get_from_hash(s)){ person.set_engage_skill(engage_attack); }
            else { person.set_engage_skill(SkillData::null()); }
        }
    }
    pub fn reset_engage_skill(&self) {
        let person = self.get_person();
        if let Some(god) = EmblemPool::get_paralogue_custom_emblem(person){
            if let Some(engage_attack) = to_opt(god.get_engage_attack()).and_then(|sid| to_opt(SkillData::get(sid))){
                person.set_engage_skill(engage_attack);
            }
        }
        else {
            if let Some(engage_attack) = self.engage_atk.map(|s| SkillData::try_get_from_hash(s)){ person.set_engage_skill(engage_attack); }
            else { person.set_engage_skill(SkillData::null()); }
        }
    }
    pub fn get_person(&self) -> PersonData { PersonData::try_get_from_hash(self.hash) }
    pub fn is_paralogue(&self) -> bool {
        PersonData::try_get_from_hash(self.hash).get_pid().to_rust_string().contains("PID_S0")
    }
}
pub fn get_level_data(god: GodData) -> Option<List_1<GodGrowthData_LevelData>> {
    let (found, list) = GodGrowthData::s_level_lists().try_get_value(god.get_grow_table());
    if found && !list.is_null() { Some(list) } else { None }
}