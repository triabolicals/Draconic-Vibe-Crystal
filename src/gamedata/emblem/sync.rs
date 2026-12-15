use std::collections::HashMap;
use engage::{
    app::{IStructBase, IStructDataArray_1Methods, IGodGrowthDataMethods, IRandom_2Methods, IRingDataMethods, Random_2, RingData, SkillArray},
    system::collections::generic::IList_1,
};
use outfit_core::Randomizer;
use crate::dvc::DVCBlackLists;
use super::*;

#[derive(Clone, PartialEq)]
pub struct SkillGroup {
    pub group: i32,
    pub indexes: Vec<i32>,
    pub emblem_index: Option<usize>,
    pub can_inherit: bool,
    pub is_sync: bool,
}

impl SkillGroup {
    pub fn new(skill: SkillData) -> Self {
        let mut indexes = vec![skill.index()];
        if skill.hash() == EmblemSkillPool::BOOK_OF_WORLDS || skill.get_group() == 0 || skill.high_skill().is_null() {
            Self { group: 0, indexes, can_inherit: skill.get_inheritance_cost() > 0, emblem_index: None, is_sync: false }
        }
        else {
            let mut current = skill;
            while !current.high_skill().is_null() {
                let index = current.high_skill().index();
                indexes.push(index);
                current = current.high_skill();
            }
            Self { group: skill.get_group(), indexes, can_inherit: skill.get_inheritance_cost() > 0, emblem_index: None, is_sync: false }
        }
    }
    pub fn new_emblem(skill: SkillData, emblem: usize, is_sync: bool) -> Self {
        let mut new = Self::new(skill);
        new.emblem_index = Some(emblem);
        new.is_sync = is_sync;
        new
    }
    pub fn from_index(index_low: i32, can_inherit: bool, group: i32) -> Self {
        let indexes = vec![index_low];
        Self { indexes, can_inherit, group, emblem_index: None, is_sync: false }
    }
    pub fn new_from_index(index_low: i32, index_high: i32, can_inherit: bool, group: i32, emblem: usize, is_sync: bool) -> Self {
        let indexes = vec![index_low, index_high];
        Self { indexes, can_inherit, group, emblem_index: Some(emblem), is_sync, }
    }
    pub fn has_skill(&self, index: i32) -> bool { self.indexes.iter().any(|x| *x == index) }
}

pub struct EmblemSkillPool {
    pub engage_skill: Vec<i32>,
    pub groups: Vec<Vec<SkillGroup>>,
    pub syncs: Vec<Vec<SkillGroup>>,
    pub extra_syncs: Vec<i32>,
    pub inherit_list: Vec<SkillGroup>,
}

impl EmblemSkillPool {
    pub const LAGUZ_FRIEND: i32 = -1896506321;
    pub const BOOK_OF_WORLDS: i32 = 106021179;
    pub const EMBLEM_SWITCH_SKILLS: [i32; 2] = [ 1238512915, 924387794]; // Friendly Rivarly, Night and Day
    pub const DARK_EMBLEM_SKILLS: [(i32, i32); 6] = [
        (40103191, 976162037), (870225249, 557493185), (1467048018, 659396462), (1876651662, -1416849344),
        (-1255795212, 459105266),  (1467048018, -1825135112),
    ];
    // Lunar Brace, Solar Brace, Eclipse Brace, Gentility, Bravery, Blue Skies
    pub const EIRIKA_SYNCS: [i32; 12] = [
        1166279381, 1203307432, 244739392, 446418448, 933063973, -1323396701,
        1137740356, -1874837901, 919405771, -213541829, -1311625676, 1981791378
    ];
    pub fn valid_skill(skill_data: SkillData) -> bool {
        if !SkillPool::valid_skill(skill_data) { false }
        else {
            let hash = skill_data.hash();
            hash != SkillPool::NONE && !Self::EMBLEM_SWITCH_SKILLS.contains(&hash) &&
                !Self::EIRIKA_SYNCS.contains(&hash) && !SkillPool::GAMBIT_CHANGE.contains(&hash)
        }
    }
    pub fn can_replace_sync(skill_data: SkillData) -> bool {
        let hash = skill_data.hash();
        skill_data.get_flag().value & 1 == 0 &&
            hash != Self::LAGUZ_FRIEND && !Self::EMBLEM_SWITCH_SKILLS.contains(&hash)
    }
    pub fn get_priority(skill_data: SkillData) -> i32 {
        if skill_data.hash() == Self::BOOK_OF_WORLDS { 0 } else { get_priority_count(skill_data) }
    }
    pub fn init() -> Self {
        let mut groups = vec![Vec::new(); 6];
        let mut syncs = vec![Vec::new(); 6];
        let mut engage_skill = vec![];
        let mut inherit_list: Vec<SkillGroup> = vec![];
        // Add Eirika Skills Separately
        for x in 0..6 {
            let s = (SkillData::try_get_from_hash(Self::EIRIKA_SYNCS[x]), SkillData::try_get_from_hash(Self::EIRIKA_SYNCS[x+6]));
            syncs[1].push(SkillGroup::new_from_index(s.0.index(), s.1.index(), s.0.get_inheritance_cost() != 0, s.0.get_group(), 11, true));
            groups[1].push(SkillGroup::new_from_index(s.0.index(), s.1.index(), s.0.get_inheritance_cost() != 0, s.1.get_group(), 11, true));
        }
        let mut extra_syncs: Vec<i32> =
            SkillPool::GAMBIT_CHANGE.iter()
                .map(|x| SkillData::try_get_from_hash(*x).index())
                .collect();

        RingData::get_list().iter()
            .flat_map(|x| x.get_equip_skills().m_list().iter() )
            .map(|mut x| (x.value as i32 & 0xFFF, x.get_skill()))
            .filter(|(i, x)| Self::valid_skill(*x))
            .for_each(|(i, _)| { if !extra_syncs.contains(&i) { extra_syncs.push(i); } });

        let mut count = 0;
        let level_data = GodGrowthData::s_level_lists();
        GodGrowthData::get_list().items().iter().filter(|v| !v.is_null())
            .flat_map(|v| v.items().iter().filter(|v| !v.is_null()))
            .for_each(|v|{
               if let Some(skills) =  to_opt(v.get_inheritance_skills()) {
                   skills.iter().flat_map(|sid| to_opt(SkillData::get(sid)))
                       .for_each(|inherit_skill|{
                           let index = inherit_skill.index();
                           if !inherit_list.iter().any(|x| x.has_skill(index)) { inherit_list.push(SkillGroup::new(inherit_skill)); }
                       });
               }
            });
        GodData::get_list().iter()
            .filter(|x| x.get_force_type().value == 0 && !x.get_grow_table().is_null() )
            .enumerate()
            .flat_map(|x| to_opt(level_data.try_get_value(x.1.get_grow_table()).1).zip(Some(x.0)))
            .for_each(|(x, i)|{
                let max_level = x.get(0);
                max_level.get_synchro_skills().m_list().iter().chain(max_level.get_engaged_skills().m_list().iter())
                    .map(|mut x| x.get_skill()).filter(|s| Self::valid_skill(*s))
                    .map(|skill| get_lowest_priority(skill))
                    .for_each(|x| {
                        let diff = Self::get_priority(x);
                        if let Some(s_group) = syncs.get_mut(diff as usize).filter(|s| !s.iter().any(|v| v.has_skill(x.index()))){
                            s_group.push(SkillGroup::new_emblem(x, i, true));
                        }
                        if let Some(s_group) = groups.get_mut(diff as usize).filter(|s| !s.iter().any(|v| v.has_skill(x.index()))){
                            s_group.push(SkillGroup::new_emblem(x, i, true));
                        }
                    });
                if let Some(skill) = find_first_non_hidden(x.get(0).get_engage_skills()) {
                    skill.set_private_flag(SkillData_PrivateFlags{value: skill.get_private_flag().value|16});
                    engage_skill.push(skill.index());
                }
                count+= 1;
            });

        let black_list = DVCBlackLists::get_read();
        SkillData::get_list().iter()
            .filter(|s| Self::valid_skill(*s) && s.low_skill().is_null() && s.get_priority() < 50 && s.get_flag().value & 959 == 0 && black_list.skill.allowed_index(s.hash()))
            .for_each(|x| {
                let diff = Self::get_priority(x);
                if let Some(s_group) = groups.get_mut(diff as usize).filter(|s| !s.iter().any(|v| v.has_skill(x.index()))){
                    let s = SkillGroup::new(x);
                    s_group.push(s);
                }
            });
        println!("Finished with Emblem Skill Pool");
        println!("Sync Groups: {}", syncs.iter().map(|v| v.len()).sum::<usize>());
        println!("Inherit Groups: {}", inherit_list.len());
        println!("Total: {}", groups.iter().map(|v| v.len()).sum::<usize>());
        Self { syncs, groups, extra_syncs, engage_skill, inherit_list }
    }
    pub fn get_skill_pool(&self, is_sync: bool, diff: usize) -> EmblemSkillRandomizerPool {
        let pool = if is_sync { &self.syncs[diff] } else { &self.groups[diff] };
        let inherit: Vec<SkillGroup> = self.inherit_list.iter().filter(|l| l.indexes.len() == (diff+1)).map(|x| x.clone()).collect();
        let mut non_inherit: Vec<_> = pool.iter().filter(|x| !x.can_inherit).map(|x| x.clone()).collect::<Vec<_>>();
        if diff == 0 {
            self.extra_syncs.iter().for_each(|x| {
                let s = SkillGroup::from_index(*x, false, 1000);
                non_inherit.push(s);
            });
        }
        EmblemSkillRandomizerPool { inherit, non_inherit, }
    }
    pub fn get_chaos_inherit(&self) -> Vec<SkillGroup> {
        let mut s: Vec<SkillGroup> = self.groups.iter().flat_map(|v| v.iter()).map(|x| x.clone()).collect();
        s.extend(self.extra_syncs.iter().map(|x| SkillGroup::from_index(*x, false, 1000)));
        s.extend(self.engage_skill.iter().map(|x| SkillGroup::from_index(*x, false, 1000)));
        s
    }
}

pub struct EmblemSkillRandomizer {
    pub random_skill: HashMap<i32, i32>,
    pub chaos_skill: HashMap<i32, i32>,
    pub chaos_inherit: HashMap<i32, i32>,
    pub chaos_engage: HashMap<i32, i32>,
    pub random_engage: HashMap<i32, i32>,
    pub random_inherit: HashMap<i32, i32>,
    pub random_gambits: [i32; 3],
    pub chaos_gambits: [i32; 3],
    pub random_sp: HashMap<i32, i32>,
}

pub struct EmblemSkillRandomizerPool {
    inherit: Vec<SkillGroup>,
    non_inherit: Vec<SkillGroup>,
}
impl EmblemSkillRandomizerPool {
    pub fn get_random2(&mut self, rng: Random_2) -> Option<SkillGroup> {
        if self.inherit.len() > 0 {
            if self.non_inherit.len() > 0 && rng.get_value_2(2) == 1 { self.non_inherit.get_remove(rng) }
            else { self.inherit.get_remove(rng) }
        }
        else { self.non_inherit.get_remove(rng) }
    }
    pub fn get_random(&mut self, rng: Random_2, is_inherit: bool, exclude_extra: bool) -> Option<SkillGroup> {
        let pool = if is_inherit { &mut self.inherit } else { &mut self.non_inherit };
        let pool_len = pool.len() as i32;
        if !is_inherit && exclude_extra && pool_len > 5 {
            let mut counter = 0;
            while counter < 10 {
                let selection = rng.get_value_2( pool_len ) as usize;
                if pool[selection].group != 1000 { return Some(pool.swap_remove(selection)); }
                else { counter += 1; }
            }
            None
        }
        else if pool_len > 1 {
            let selection = rng.get_value_2( pool_len ) as usize;
            Some(pool.swap_remove(selection))
        }
        else { None }
    }
}
impl EmblemSkillRandomizer {
    pub fn init() -> Self {
        Self {
            random_sp: HashMap::new(),
            random_gambits: [-1; 3],
            chaos_gambits: [-1; 3],
            random_skill: HashMap::new(),
            random_inherit: HashMap::new(),
            chaos_skill: HashMap::new(),
            chaos_inherit: HashMap::new(),
            chaos_engage: HashMap::new(),
            random_engage: HashMap::new(),
        }
    }
    pub fn get_random_inherit_cost(&self, skill: SkillData) -> i32 {
        self.random_sp.get(&skill.hash()).map(|v| *v).unwrap_or(1000 + skill.get_priority() as i32 * 500)
    }
    pub fn randomize(&mut self, game_data: &GameData) {
        let rng = DVCVariables::get_rng();
        let pool = &game_data.skill_pool.emblem_skill;
        self.random_skill.clear();
        self.chaos_skill.clear();
        self.chaos_inherit.clear();
        self.random_engage.clear();
        self.chaos_engage.clear();
        self.random_inherit.clear();
        self.random_sp.clear();
        let mut has_extra = [false; 200];
        let skill_data = SkillData::get_list();
        pool.groups.iter().enumerate().for_each(|(diff, g)| {
            let increase = ((9000 - 2500) / (50 * (diff + 1))) as i32;
            g.iter().for_each(|x| {
                let mut sp = 100 + 50 * rng.get_value_2(49);
                x.indexes.iter().for_each(|&x| {
                    if pool.engage_skill.contains(&x) { sp = 5000 + rng.get_value_2(10) * 500; }
                    self.random_sp.insert(skill_data.get(x).hash(), sp);
                    sp += increase * rng.get_value_2(increase);
                });
            })
        });
        let emblem_count = game_data.emblem_pool.emblem_data.len();
        let chaos_pool = pool.get_chaos_inherit();
        // Chaos Inherit
        let inherit_flatten: Vec<i32> = pool.inherit_list.iter().flat_map(|v| v.indexes.iter()).map(|i| *i).collect();
        let mut chaos_inherit_pool_flat: Vec<i32> = chaos_pool.iter().flat_map(|v| v.indexes.iter()).map(|i| *i).collect();
        chaos_inherit_pool_flat.shuffle(rng, 2*emblem_count as i32);

        self.chaos_inherit = inherit_flatten.iter().zip(chaos_inherit_pool_flat.iter()).map(|(x1, x2)|(*x1, *x2)).collect();
        // Random Inherit
        for diff in 1..7 {
            let s: Vec<_> = pool.inherit_list.iter().filter(|v| v.indexes.len() == diff).flat_map(|v| v.indexes.iter() ).map(|v| *v).collect();
            let mut chunks: Vec<_> = s.chunks(diff).collect();
            let chunks2 = chunks.clone();
            chunks.shuffle(rng, emblem_count as i32);
            self.random_inherit.extend(
                chunks.iter().zip(chunks2.iter())
                    .flat_map(|(c1, c2)| c1.iter().zip(c2.iter()))
                    .map(|(i, r)| (*i, *r))
            );
        }
        pool.syncs.iter().enumerate().for_each(|(diff, skill_groups)| {
            let mut avail_sync = pool.get_skill_pool(true, diff);
            let mut avail_chaos = pool.get_skill_pool(false, diff);
            skill_groups.iter().for_each(|original_skill_group|{
                let can_inherit = original_skill_group.can_inherit;
                let extra1 = original_skill_group.emblem_index.map(|x1| has_extra[x1]).unwrap_or(false);
                let extra2 = original_skill_group.emblem_index.map(|x1| has_extra[x1+50]).unwrap_or(false);
                // Sync to Random Sync [Inherit must match]
                if let Some(sync_group) = avail_sync.get_random(rng, can_inherit, extra1) {
                    if sync_group.group == 1000 { if let Some(x1) = original_skill_group.emblem_index { has_extra[x1] = true; } }
                    self.random_skill.extend(original_skill_group.indexes.iter().zip(sync_group.indexes.iter()));
                }
                // Skill to Chaos Skill
                if let Some(chaos_group) = avail_chaos.get_random(rng, can_inherit, extra2) {
                    if chaos_group.group == 1000 { if let Some(x1) = original_skill_group.emblem_index { has_extra[x1+50] = true; } }
                    self.chaos_skill.extend(original_skill_group.indexes.iter().zip(chaos_group.indexes.iter()));
                }
            });
            if diff == 0 {
                for x in 0..3 {
                    self.random_gambits[x] = avail_sync.get_random2(rng).map(|x| x.indexes[0]).unwrap_or(-1);
                    self.chaos_gambits[x] = avail_chaos.get_random2(rng).map(|x| x.indexes[0]).unwrap_or(-1);
                }
                pool.engage_skill.iter().enumerate().for_each(|(i, x)| {
                    if let Some(g) = avail_chaos.get_random(rng, false, has_extra[i + 50])
                        .or_else(|| avail_chaos.get_random(rng, true, has_extra[i + 50]))
                    {
                        self.chaos_engage.insert(*x, g.indexes[0]);
                    }
                });
            }
        });
        let mut engage_pool: Vec<_> = pool.engage_skill.iter().filter(|x| **x > 0).map(|x| *x).collect();
        pool.engage_skill.iter().enumerate().filter(|x| *x.1 > 0).for_each(|(_, x)| {
            if engage_pool.len() > 1 {
                let selection = rng.get_value_2(engage_pool.len() as i32) as usize;
                let index = engage_pool.swap_remove(selection);
                self.random_engage.insert(*x, index);
            } else { self.random_engage.insert(*x, engage_pool[0]); }
        });
        EmblemSkillPool::DARK_EMBLEM_SKILLS.iter().for_each(|x| {
            if let Some(x) = to_opt(SkillData::try_get_from_hash(x.0)).zip(to_opt(SkillData::try_get_from_hash(x.1)))
                .map(|s|(s.0.index(), s.1.index()))
            {
                if let Some(s) = self.random_engage.get(&x.1) { self.random_engage.insert(x.0, *s); }
                if let Some(s) = self.chaos_engage.get(&x.1) { self.chaos_engage.insert(x.0, *s); }
                if let Some(s) = self.random_skill.get(&x.1) { self.random_skill.insert(x.0, *s); }
                if let Some(s) = self.chaos_skill.get(&x.1) { self.chaos_skill.insert(x.0, *s); }
            }
        });
    }
    pub fn generate_unit_inherit(game_data: &GameData, unit: Unit) -> HashMap<i32, i32> {
        let rng = DVCVariables::create_hash_rng(unit.get_person().hash(), 2);
        let pool = &game_data.skill_pool.emblem_skill;
        let chaos_pool = pool.get_chaos_inherit();
        let mut map = HashMap::new();
        for diff in 1..7 {
            let s: Vec<_> = pool.inherit_list.iter().filter(|v| v.indexes.len() == diff).flat_map(|v| v.indexes.iter() ).map(|v| *v).collect();
            let s2: Vec<_> = chaos_pool.iter().filter(|v| v.indexes.len() == diff).flat_map(|v| v.indexes.iter() ).map(|v| *v).collect();
            let chunks: Vec<_> = s.chunks(diff).collect();
            let mut chunks2: Vec<_> = s2.chunks(diff).collect();
            chunks2.shuffle(rng, 5);
            map.extend(
                chunks.iter().zip(chunks2.iter())
                    .flat_map(|(c1, c2)| c1.iter().zip(c2.iter()))
                    .map(|(i, r)| (*i, *r))
            );
        }
        map
    }
    pub fn get_inherit(&self, skill: SkillData) -> Option<SkillData> {
        let index = skill.index();
        match DVCVariable::EmblemInherit.get_value() {
            0 => Some(self.get_sync_replacement_index(index)),
            1 => self.random_inherit.get(&index).or_else(|| self.random_skill.get(&index)).cloned(),
            2 => self.chaos_inherit.get(&index).or_else(|| self.chaos_skill.get(&index)).cloned(),
            _ => None
        }.map(|index| SkillData::try_get_2(index))
    }
    pub fn get_sync_replacement_index(&self, index: i32) -> i32 {
        match DVCVariable::EmblemSyncSkill.get_value() {
            1 => { self.random_skill.get(&index).map(|v| *v).unwrap_or(index) }
            2 => { self.chaos_skill.get(&index).map(|v| *v).unwrap_or(index) }
            _ => index
        }
    }
    pub fn get_sync_replacement_skill(&self, index: i32) -> SkillData {
        SkillData::try_get_2(self.get_sync_replacement_index(index))
    }
    pub fn get_engage_skill_index(&self, index: i32) -> i32 {
        match DVCVariable::EmblemEngageSkill.get_value() {
            1 => { self.random_engage.get(&index).map(|v| *v).unwrap_or(index) }
            2 => { self.chaos_engage.get(&index).map(|v| *v).unwrap_or(index) }
            _ => index
        }
    }
    /*
    pub fn get_replacement_engage_enemy(&self, index: i32) -> Option<SkillData> {
        let skill = SkillData::try_get_2(self.get_engage_skill_index(index));
        let skill_hash = skill.hash();
        if let Some(dark) = DARK_EMBLEM_SKILLS.iter().find(|s| s.1 == skill_hash) {
            Some(SkillData::try_get_from_hash(dark.0))
        }
        else { Some(skill) }
    }
    pub fn get_replacement_skill_enemy(&self, index: i32) -> Option<SkillData> {
        let skill = self.get_sync_replacement_skill(index);
        let skill_hash = skill.hash();
        if let Some(dark) = DARK_EMBLEM_SKILLS.iter().find(|s| s.1 == skill_hash) {
            Some(SkillData::try_get_from_hash(dark.0))
        }
        else { Some(skill) }
    }
     */
    pub fn change_skill_array(&self, array: SkillArray) {
        array.m_list().iter().for_each(|mut s| {
            let x = (s.value & 0xFFF) as i32;
            let new_x = self.get_sync_replacement_index(x);
            let new_x = if x != new_x { new_x } else { self.get_engage_skill_index(x) };
            s.set_index(new_x);
        })
    }
    pub fn commit_stats(&self, data: &GameData) {
        let stat = DVCFlags::EmblemStats.get_value();
        if stat {
            let rng = DVCVariables::get_rng();
            data.emblem_pool.emblem_data.iter()
                .flat_map(|g| g.get_level_data())
                .for_each(|g| {
                    let stat_boosts = get_stats_boosts(rng);
                    g.iter().for_each(|l|{
                        let sync = l.get_synchro_skills().m_list();
                        let engaged = l.get_engaged_skills().m_list();
                        let sync_change: Vec<_> = l.get_synchro_skills().m_list().iter().enumerate().filter(|(_, s)| data.skill_pool.is_emblem_stat_boost(*s))
                            .zip(stat_boosts.iter())
                            .map(|((pos, mut s), &i)|{
                                let level =  to_opt(s.get_skill()).map(|s| if s.get_priority() == 0 { 0 } else { s.get_priority() - 1 } as usize).unwrap_or(0);
                                (pos, data.skill_pool.emblem_stat_boost[i * 10 + level])
                            }).collect();

                        let engaged_change: Vec<_> = l.get_engaged_skills().m_list().iter().enumerate().filter(|(_, s)| data.skill_pool.is_emblem_stat_boost(*s))
                            .zip(stat_boosts.iter())
                            .map(|((pos, mut s), &i)|{
                                let level =  to_opt(s.get_skill()).map(|s| if s.get_priority() == 0 { 0 } else { s.get_priority() - 1 } as usize).unwrap_or(0);
                                (pos, data.skill_pool.emblem_stat_boost[i * 10 + level])
                            }).collect();

                        sync_change.into_iter().for_each(|(pos, index)| {
                            let mut entity = IList_1Methods::get_item(sync, pos as i32);
                            entity.set_index(index);
                            sync.set_item(pos as i32, entity);
                        });
                        engaged_change.into_iter().for_each(|(pos, index)| {
                            let mut entity = IList_1Methods::get_item(engaged, pos as i32);
                            entity.set_index(index);
                            engaged.set_item(pos as i32, entity);
                        });
                    });
                });
        }
        else { data.emblem_pool.emblem_data.iter().for_each(|e|{ e.reset_stats(data); }) };
    }
    pub fn commit(&self, data: &GameData) {
        let sync = DVCVariable::EmblemSyncSkill.get_value();
        let engage = DVCVariable::EmblemEngageSkill.get_value();
        data.emblem_pool.emblem_data.iter().for_each(|e|{ e.reset_all_skills(); });
        data.emblem_pool.emblem_persons.iter().for_each(|e|{ e.reset_skill(); });
        if !DVCFlags::RandomEnable.get_value() {
            self.commit_gambit_skill(true);
            return;
        }
        if engage != 0 {  // Engage Skill
            data.emblem_pool.emblem_data.iter()
                .flat_map(|g| g.get_level_data())
                .flat_map(|l| l.iter())
                .for_each(|g| {
                    let skills = g.get_engage_skills().m_list();
                    let engaged_skill_indexes = skills.iter().map(|s| self.get_engage_skill_index(s.value as i32 & 0xFFF)).collect::<Vec<i32>>();
                    engaged_skill_indexes.into_iter().enumerate().for_each(|(i, new_skill_index)| {
                        let mut entity = IList_1Methods::get_item(skills, i as i32);
                        entity.set_index(new_skill_index);
                        skills.set_item(i as i32, entity);
                    });
                });
        }
        if sync != 0 {  // Sync
            data.emblem_pool.emblem_data.iter()
                .flat_map(|g| g.get_level_data())
                .flat_map(|l| l.iter())
                .for_each(|g|{
                    let skill_s = g.get_synchro_skills().m_list();
                    let skill_e = g.get_engaged_skills().m_list();
                    let replaced_s = skill_s.iter().map(|s| self.get_sync_replacement_index(s.value as i32 & 0xFFF)).collect::<Vec<i32>>();
                    let replaced_e = skill_e.iter().map(|s| self.get_sync_replacement_index(s.value as i32 & 0xFFF)).collect::<Vec<i32>>();
                    replaced_s.into_iter().enumerate().for_each(|(i, new_skill_index)| {
                        let mut entity = IList_1Methods::get_item(skill_s, i as i32);
                        entity.set_index(new_skill_index);
                        skill_s.set_item(i as i32, entity);
                    });
                    replaced_e.into_iter().enumerate().for_each(|(i, new_skill_index)| {
                        let mut entity = IList_1Methods::get_item(skill_e, i as i32);
                        entity.set_index(new_skill_index);
                        skill_e.set_item(i as i32, entity);
                    })

                });
        }
        self.commit_gambit_skill(false);
        if sync != 0 || engage != 0 {
            data.emblem_pool.emblem_persons.iter()
                .for_each(|p|{
                    let person = p.get_person();
                    if let Some(god) = EmblemPool::get_paralogue_custom_emblem(person){ p.update_with_god(god); }
                    else {
                        self.change_skill_array(person.get_common_skills());
                        self.change_skill_array(person.get_normal_skills());
                        self.change_skill_array(person.get_hard_skills());
                        self.change_skill_array(person.get_lunatic_skills());
                    }
                });
        }
    }
    pub fn commit_gambit_skill(&self, reset: bool) {
        let sync_mode = DVCVariable::EmblemSyncSkill.get_value();
        if reset || sync_mode == 0 { SkillPool::reset_gambit(); }
        else {
            let gambit = SkillData::get("SID_計略".into());
            let gambit_change_skills = gambit.change_skills();
            if gambit_change_skills.len() == 3 {
                let gambit_list = if sync_mode == 1 { &self.random_gambits } else { &self.chaos_gambits };
                for i in 0..3 { gambit_change_skills.set(i, SkillData::try_get_2(gambit_list[i])); }
            }
        }
    }
}

pub fn get_lowest_priority(skill: SkillData) -> SkillData {
    if let Some(pos) = EmblemSkillPool::EIRIKA_SYNCS.iter().position(|s| *s == skill.hash()) {
        if pos >= 6 { return SkillData::try_get_from_hash( EmblemSkillPool::EIRIKA_SYNCS[ pos - 6 ]) }
        else { return skill; }
    }
    if skill.low_skill().is_null() { skill }
    else {
        let mut current = skill;
        while !current.low_skill().is_null() { current = current.low_skill(); }
        current
    }
}
pub fn get_highest_priority(skill: SkillData) -> SkillData {
    if let Some(pos) = EmblemSkillPool::EIRIKA_SYNCS.iter().position(|s| *s == skill.hash()) {
        if pos < 6 { return SkillData::try_get_from_hash( EmblemSkillPool::EIRIKA_SYNCS[ pos + 6 ]) }
        else { return skill; }
    }
    if skill.high_skill().is_null() { skill }
    else {
        let mut current = skill;
        while !current.high_skill().is_null() { current = current.high_skill(); }
        current
    }
}
fn get_priority_count(skill: SkillData) -> i32 {
    let mut count = 0;
    let current = get_lowest_priority(skill);
    if current.high_skill().is_null() { return 0;}
    let mut current = skill;
    while !current.high_skill().is_null() {
        current = current.high_skill();
        count += 1;
    }
    count
}

pub fn get_stats_boosts(rng: Random_2) -> [usize; 5] {
    let mut v: Vec<usize> = (0..11).collect();
    v.remove(9);    // remove sight
    let mut out: [usize; 5] = [0; 5];
    for x in 0..5 { out[x] = v.get_remove(rng).unwrap(); }
    out
}