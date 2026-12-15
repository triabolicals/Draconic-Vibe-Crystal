use std::collections::HashSet;
use std::io::{Cursor, Read};
use super::*;
use engage::{
    app::{GodData, IBitField32, ICapabilityBase_1Methods, IRandom_2Methods, ISkillArray, ISkillArrayMethods, ISkillData, ISkillDataMethods, IStructBase, IStructData_1Methods, Random_2, SkillArray, SkillArray_Entity, SkillData},
    List_1Ext
};
use engage::app::ISingletonClass_1Methods;
use outfit_core::Randomizer;
use unity::il2cpp::Il2CppRGCTXData;
use crate::dvc::sync::EmblemSkillPool;
use crate::utils::to_opt;

pub const ORIGINAL_HASHS: [i32; 327] = [
    -1132334580, -510782314, -878908402, -1133196748, 1164845186, 1356148919, 1253459568, -1964651681,
    -115206451, -79405160, 1852303528, -31480042, 1217908670, 158456582, 1753072349, 964350418,
    -1291400602, -1643550352, 1350039474, 1349984976, 587764787, -1373489752, -627059485, -960798956,
    -1405656463, -674531488, -1503512249, 1139386743, -278393681, -781698470, 2088247872, -2080046495,
    -141161223, 890518611, 935808206, 1153158983, 616419719, 1170660186, 1959889778, 1996472666,
    -1437119426, 998784515, 205133495, 1946578018, -340794189, -1660186368, -763157746, 225964694,
    -160659471, -705322873, -1155500175, 810974046, -440496101, 111879258, -254058538, 1131060897,
    -1744811413, 870344373, -896906618, -891568689, -473655301, 1196569321, 1174462087,
    -1981647314, 432092216, 497511095, -892104300, -552676105, 1920560263, 677718944, 753449214,
    -2056031782, 138277781, -1916632770, -1937045741, 1738880687, 157075233, -867422055, 1796625007,
    -2108449409, -1600614479, 280744365, 1265530928, -342759583, -1309962937, -878519660, 1528427442,
    -2124277356, -400016332, 1971016589, 763905162, 1450069355, 427826007, 1740790246, -2032795903,
    -234363804, 1876651662, -1831466809, -303092146, -31272905, -1434010071, 529226951, -926557560,
    -244986558, -1061191565, 941701261, 226537698, 1739651260, -629634126, 1379744328, -1695187553,
    -505580457, -1164088525, 1217478562, -639337449, 983815323, -353939702, 534445280, 1955133789,
    -603137650, -433480857, 29919765, -1380757291, 1987087409, 768351239, -1650640255, 191665449,
    -886794696, -90222399, 260399076, -1309425929, -736883027, 1150968305, 923299809, 1298841218,
    -896060322, 2073177508, 963888218, 1559654908, -1408159835, 678709512, -1306284738, 41966970,
    -905840578, 578143325, -511132208, -517657954, 1295462878, -772721089, 972572663, 1994101700,
    -968249463, 106021179, -978905619, 983863801, 871049068, -679359997, -1093828620, 1427460954,
    1084111068, 1238512915, 1166279381, 446418448, -891909466, -1144316350, 1689282033, -1139555539,
    1107308702, -1537759959, 1304256837, -1191094349, -676972913, 161946646, -1864139645, -1255989066,
    1124471852, 1349985708, 1806414553, 1513017457, -1888245068, 1877529898, 1756552936, 311591062,
    112775702, -1255942569, 377737708, -741532861, -1360980622, -1535470911, -2144505549, -610536379,
    1464026592, -1002178481, 1706425885, 440730205, -269310831, -1233433678, 1825376621, 1428191993,
    153911020, -409583728, 2131886889, 1667303222, 349176982, 1594206452, -1400182707, -397455877,
    1597801425, 1440413075, 2049723855, 870225249, 1610118304, 1249281637, 2100465602, -150291248,
    1612491225, 447183045, -57984969, -887038542, 396854214, -227333469, 680730147, -100615626,
    1739377648, -1722232754, -1803246659, -1782789070, 1929884774, -1950785981, 1974274465, 864383014,
    1888352527, -1279013693, -1872726531, -1301523378, 1723834087, -2019075830, -1255795212, -121930619,
    2040749876, 1280738069, 1372219878, 1588132259, 1444729100, -726533787, 1694335763, 418790562,
    2052468034, -551817903, 304915278, 2076727598, 1319360573, -139253, -802272176, -1603055600,
    346442704, 887009784, 1482342546, -1323584680, 491195469, 2118088045, -1292404882, 142773936,
    346803964, -891638473, -25155862, 831244311, 1931977006, -1166767154, 530988643, -1915203611,
    684314653, 1506361126, 1903152975, -154826424, 351463881, 318295931, -1642939786, 606774083,
    741432687, 1041615282, 29918344, -694696212, -1125197169, -1777953781, 858228979, 1892325539,
    81660217, -891999872, -410572990, -1449515105, 1678563637, 1808421971, -1685828650, -132897889,
    845916336, 2101033688, -635980247, 1918548995, -898853202, -1594880144, 679057191, 1140402621,
    933055321, -1896506321, 1919078562, 188563602, -1449828754, 1854169699, -1130711135,
    966174015, 967960321, 760312495, 1474438402, -1482418319, 924387794, -47761637, -1370924721,
    976162037, 40103191, 902118762, 659396462, 899393864, -1090867505, 1107296556, 1464546813,
    323344826,
];

pub struct SkillPool {
    pub emblem_stat_boost: [i32; 110],
    pub engage_attacks: Vec<(i32, i32)>,    // Skill Hash and Weapon Prohibit
    pub pool: Vec<i32>, // General Skill Pool
    pub non_upgrades: Vec<i32>, // Personal + Jobs
    pub emblem_skill: EmblemSkillPool,
    pub job_restrictions: SkillRestriction,
}
pub struct SkillWeaponRestrictions { pub hash: i32, pub mask: i32, }
pub struct SkillRestriction { pub list: Vec<SkillWeaponRestrictions>}

impl SkillRestriction {
    pub fn is_valid_for_weapon_mask(&self, skill: SkillData, job_mask: i32) -> bool {
        !self.list.iter().any(|restriction| restriction.hash == skill.hash() && restriction.mask & job_mask == 0)
    }
    pub fn init() -> Self {
        let mut list: Vec<SkillWeaponRestrictions>  = Vec::new();
        let data = include_bytes!("SkillRestrictions.bin");
        let size = data.len() as u64;
        let mut skill = Cursor::new(data);
        let mut skill_hash: [u8; 4] = [0; 4];
        let mut skill_mask: [u8; 2] = [0; 2];
        let mut hashes = vec![];
        while skill.position() < size {
            if skill.read_exact(&mut skill_hash).is_ok() {
                if skill.read_exact(&mut skill_mask).is_ok() {
                    let hash = i32::from_be_bytes(skill_hash);
                    let mask = u16::from_be_bytes(skill_mask) as i32;
                    hashes.push(hash);
                    list.push(SkillWeaponRestrictions { hash, mask });
                }
            }
        }
        list.extend(
            SkillData::get_list().iter()
                .filter(|s| !hashes.contains(&s.hash()) && s.get_weapon_prohibit().m_value() != 0 && s.get_flag().value & 63 == 0 )
                .map(|skill| SkillWeaponRestrictions { hash: skill.hash(), mask: 1024 - skill.get_weapon_prohibit().m_value()  })
        );
        SkillRestriction{ list }
    }
}

pub struct SkillsList { pub list: Vec<SkillArray_Entity> }

impl SkillsList {
    pub fn from_skill_array(array: SkillArray) -> Self {
        Self { list: array.m_list().iter().map(|e| e ).collect() }
    }
    pub fn set_skill_array(&self, array: SkillArray) {
        array.clear();
        self.list.iter().for_each(|e|{
            let mut e = e.clone();
            let skill = e.get_skill();
            let category = e.get_category();
            if !skill.is_null() { array.add_2(skill, category, 0); }
        });
    }
}

impl SkillPool {
    pub const ECHO: i32 = 1107296556;
    pub const GAMBIT: i32 = -47761637;
    pub const GAMBIT_CHANGE: [i32; 3] = [-1158568192, -201508301, -1615410022]; // Flame, Shield, Poison
    pub const NONE: i32 = 359194254;
    pub fn valid_skill(skill: SkillData) -> bool {
        if skill.is_null() || skill.index() >= 4096 || skill.get_name().is_null() || skill.get_help().is_null() || skill.get_flag().value & 1 != 0 || !skill.root_command_skill().is_null() || skill.is_style_skill() { false }
        else { il2str(Mess::get(skill.get_name())).is_some_and(|s| s.len() > 1) && il2str(Mess::get(skill.get_help())).is_some_and(|s| s.len() > 2) }
    }
    pub fn init() -> Self {
        let mut emblem_stat_boost: [i32; 110] = [-1; 110];
        utils::override_vtable_by_slot("App", "UnitCalculator.OverlapCanRemoveCommand", 30,  overlap_can_remove_get as _);
        SkillData::get_list().iter()
            .filter(|skill| !skill.get_enhance_value().is_zero() && !skill.has_condition())
            .for_each(|skill|{
                let enhance = skill.get_enhance_value();
                for x in 0..11 {
                    if x == 9 { continue; }
                    if enhance.get(x as i32) > 0 {
                        let level = if skill.get_priority() > 0 && skill.get_priority()< 11 { skill.get_priority() - 1 } else { 0 } as usize;
                        let index = x*10 + level;
                        if emblem_stat_boost[index] == -1 { emblem_stat_boost[index] = skill.index(); }
                    }
                }
            });
        for x in 0..11 {
            if x == 9 { continue; }
            let mut last_non_zero = 0;
            for y in 0..10 {
                if emblem_stat_boost[x*10 + y] > 0 { last_non_zero = emblem_stat_boost[x*10 + y]; }
                else { emblem_stat_boost[x*10 + y] = last_non_zero; }
            }
        }
        let mut engage_attacks = vec![];
        GodData::get_list().iter()
            .filter(|s| !s.get_engage_attack().is_null() || !s.get_engage_attack_link().is_null() )
            .for_each(|g|{
                if let Some(atk) = to_opt(g.get_engage_attack()).and_then(|sid| to_opt(SkillData::get(sid))) {
                    if atk.hash() != -1279013693 {
                        let value = (atk.hash(), atk.get_weapon_prohibit().m_value());
                        if !engage_attacks.contains(&value) { engage_attacks.push(value); }
                    }
                }
                if let Some(atk) = to_opt(g.get_engage_attack_link()).and_then(|sid| to_opt(SkillData::get(sid))) {
                    let value = (atk.hash(), atk.get_weapon_prohibit().m_value());
                    if !engage_attacks.contains(&value) { engage_attacks.push(value); }
                }
            });
        let blacklist = dvc::DVCBlackLists::get_read();
        let mut non_upgrades = vec![];
        let mut pool = vec![];
        let sync_set: HashSet<i32> =
            SkillData::get_list().iter().flat_map(|s| s.sync_skills().m_list().iter())
                .map(|e| (e.value as i32) & 0xFFF)
                .collect();

        SkillData::get_list()
            .iter()
            .filter(|s| Self::valid_skill(*s) && s.get_flag().value & 63 == 0 && !blacklist.ignore_skill(*s) && s.low_skill().is_null())
            .for_each(|skill|{
                let hash = skill.hash();
                let index = skill.get_index();
                if !pool.contains(&hash){
                    if ORIGINAL_HASHS.contains(&hash) || !sync_set.contains(&index){
                        if !skill.can_override_skill() { non_upgrades.push(hash); }
                        pool.push(skill.hash());
                    }
                }
            });
        Self {
            job_restrictions: SkillRestriction::init(),
            emblem_skill: EmblemSkillPool::init(),
            engage_attacks, emblem_stat_boost, pool, non_upgrades,
        }
    }
    pub fn is_emblem_stat_boost(&self, skill_entity: SkillArray_Entity) -> bool { self.is_emblem_stat( (skill_entity.value & 0xFFF) as i32) }
    pub fn is_emblem_stat(&self, index: i32) -> bool { self.emblem_stat_boost.iter().any(|x| *x == index && index > 0 ) }
    pub fn randomize(&self, data: &GameData) {
        let personal_bl = dvc::DVCBlackLists::get_read();
        let rng = Random_2::new_2(2 * DVCVariables::get_seed() as u32);
        let mut skill_pool: Vec<_> = self.non_upgrades.iter()
            .filter(|x| !personal_bl.personal_skill.indexes.contains(*x))
            .map(|x| *x)
            .collect();

        let mut need_personal = vec![];
        data.person_pool.playable.iter()
            .for_each(|p| {
                let person = PersonData::try_get_from_hash(p.hash);
                let personal_key = format!("G_P_{}", person.get_pid());
                if GameVariableManager::is_exist(personal_key.as_str()) {
                    let hash = GameVariableManager::get_number(personal_key.as_str());
                    if let Some(pos) = skill_pool.iter().position(|x| *x == hash) { skill_pool.swap_remove(pos); }
                    else { need_personal.push(personal_key); }
                }
                else {
                    GameVariableManager::make_entry_norewind(personal_key.as_str(), 0);
                    need_personal.push(personal_key);
                }
            });
        need_personal.iter().for_each(|p|{ GameVariableManager::set_number(p.as_str(), skill_pool.get_remove(rng).unwrap_or(0)); });
        let mut jobs = Vec::new();
        JobData::get_list().iter()
            .filter(|job| { (job.get_flag().m_value() & 3 != 0 || !job.get_learning_skill().is_null()) && (job.is_high() || (job.is_low() && job.get_max_level() == 40)) })
            .for_each(|job| {
                let job_key = format!("G_L_{}", job.get_jid());
                let hash = GameVariableManager::get_number(job_key.as_str());
                if let Some(pos) = skill_pool.iter().position(|&i| i == hash) { skill_pool.swap_remove(pos); }
                else {
                    GameVariableManager::make_entry_norewind(job_key.as_str(), 0);
                    jobs.push(job);
                }
            });
        jobs.iter().for_each(|j|{
            let len = skill_pool.len();
            let weapon_mask = j.get_weapon_mask_2().m_value();
            if len > 0 {
                let mut count = 0;
                let mut new_skill_hash;
                loop {  // Keep randomizing if possible to prevent non-tome/non-staff jobs from getting tome/staff exclusive skills
                    new_skill_hash = skill_pool[rng.get_value_2(len as i32) as usize];
                    if let Some(skill) = to_opt(SkillData::try_get_from_hash(new_skill_hash)) {
                        if (skill.get_efficacy_ignore().value == 0 && data.skill_pool.job_restrictions.is_valid_for_weapon_mask(skill, weapon_mask)) || count >= 100 { break; }
                        count += 1;
                    }
                    else { break; }
                }
                GameVariableManager::set_number(format!("G_L_{}", j.get_jid()), new_skill_hash);
            }
        });
    }
    pub fn get_random_skill(&self, _difficulty: i32, rng: Random_2) -> SkillData {
        loop {
            if let Some(skill) = self.pool.get_random_element(rng).and_then(|s| to_opt(SkillData::try_get_from_hash(*s)).filter(|v| !v.is_null() && is_custom_allow(*v))){
                let chapter_completed = DVCVariables::chapter_number_complete(false) / 5;
                let mut current_skill = skill.index();
                for _ in 0..chapter_completed {
                    if let Some(higher) = to_opt(SkillData::try_get_2(current_skill)) { current_skill = higher.index(); }
                }
                if let Some(skill) = to_opt(SkillData::try_get_2(current_skill)).filter(|s| is_custom_allow(*s)) { return skill; }
            }
        }
    }
    pub fn get_random_skill_dispos(&self, difficulty: i32, rng: Random_2) -> SkillData {
        loop {
            let skill = self.get_random_skill(difficulty, rng);
            if !self.job_restrictions.list.iter().any(|x| x.hash == skill.hash()) && is_custom_allow(skill) { return skill; }
        }
    }
    pub fn reset() {
        Self::reset_echo();
        Self::reset_gambit();
    }
    pub fn reset_echo() {
        let echo = SkillData::try_get_from_hash(Self::ECHO);
        echo.m_style_skills().iter()
            .for_each(|skill| { skill.get_weapon_prohibit().set_m_value(959); });
    }
    pub fn reset_gambit() {
        let gambit = SkillData::try_get_from_hash(Self::GAMBIT);
        let gambit_change_skills = gambit.change_skills();
        if !gambit_change_skills.is_null() && gambit_change_skills.len() == 3 {
            Self::GAMBIT_CHANGE.iter()
                .map(|s| SkillData::try_get_from_hash(*s))
                .enumerate()
                .for_each(|(i, s)|{ gambit_change_skills.set(i, s); });
        }
    }
}
fn is_custom_allow(skill: SkillData) -> bool {
    if DVCFlags::CustomSkillEnemy.get_value() { true }
    else{
        let mut lowest = skill.hash();
        let mut search = skill;
        while !search.is_null() {
            lowest = search.hash();
            search = skill.low_skill();
        }
        ORIGINAL_HASHS.contains(&lowest)
    }
}
pub fn find_first_non_hidden(array: SkillArray) -> Option<SkillData> {
    find_skill_in_array(array, |skill| skill.get_flag().value & 1 == 0 && skill.index() > 0)
}
pub fn find_skill_in_array(array: SkillArray, find: impl Fn(SkillData) -> bool) -> Option<SkillData> {
    array.m_list().iter().filter_map(|e| to_opt(SkillData::try_get_2((e.value & 0xFFF) as i32)))
        .find(|s| find(*s))
}
pub fn set_first_non_hidden_index(array: SkillArray, new_skill_index: i32) {
    if let Some(pos) = array.m_list().iter().position(|e| to_opt(SkillData::try_get_2((e.value & 0xFFF) as i32)).is_some_and(|v| v.get_flag().value & 1 == 0)){
        let mut entity = array.m_list().get(pos as i32);
        entity.set_index(new_skill_index);
        array.m_list().set_item(pos as i32, entity);
    }
}
pub fn struct_list_edit() {
    let rgctx = unsafe { std::mem::transmute::<&mut Il2CppRGCTXData, &mut [&mut MethodInfo; 30]>(StructData_1::<SkillData>::class().raw_mut().rgctx_data) };
    rgctx[14].method_ptr = skill_data_list_add as _;
}
pub fn skill_data_list_add(this: List_1<SkillData>, skill: SkillData, method_info: MethodInfo) {
    if !this.iter().any(|i| i.hash() == skill.hash()) { unsafe { list_add(this, skill, method_info); } }
}
#[skyline::from_offset(0x3DE9550)]
fn list_add(this: List_1<SkillData>, skill: SkillData, method_info: MethodInfo);

fn overlap_can_remove_get(this: u64, unit: Unit, optional_method: OptionalMethod) -> f32 {
    if engage::app::MapOverlap::get_instance().is_null() { 0.0 }
    else { unsafe { overlap_can_remove_get_impl(this, unit, optional_method) } }
}

#[skyline::from_offset(0x1b4a714)]
fn overlap_can_remove_get_impl(this: u64, unit: Unit, optional_method: OptionalMethod) -> f32;