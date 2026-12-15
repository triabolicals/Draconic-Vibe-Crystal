use engage::{app::{IBitField32, Random_2}, List_1Ext};
use super::*;

pub const JOB_HASH: [i32; 111] = [
    1367578960, -1369632991, 689554073, -1369626630, 185671037, 1499787884, 185670709, -1998645787,
    185677222, 1463244270, -1274089237, 730392094, -121798307, -1165634998, 1133576057, -362221162,
    511515477, 1766556981, -1517502902, 748907755, -1955176032, -910371360, 1977191031, 7727229,
    -1536732910, -1706110952, 1462565615, 229381663, 1443627162, 624511329, 167430752, -1257479603,
    -1097089283, 1784856681, -274348868, 2019899510, -1700828674, -2114661299, 1694508683, -116808589,
    -1521107381, -463737354, -999305939, -1864726869, -932121231, -673485317, -1768549784, -412226531,
    -1008556160, 49655521, -897692291, 215311336, -828118047, -765055509, -1377297555, -2055769334,
    -1820313133, -1308218306, 742712801, 1549244198, -2126214230, -1001243599, 1942863689, 1881805028,
    -1116401495, 1156629411, 499211320, 1455055960, -22101593, 1057745236, 1992190012, 578347357,
    1196308869, 475113468, 595125119, 1851723759, 1503228531, 1749933065, 1860731459, 30291080,
    30291392, 2021853286, 1445776173, 746034087, -1028496122, -631685449, 1398652429, -1116399479,
    1156631427, -290620106, 704942064, -149285011, 1848240617, -1241492235, 352107958, 5510888,
    1982073595, -1406772370, -974713853, 266659697, -158341635, 577339931, 1316562832, -573263642,
    355160656, 842455118, 692959593, 1534528826, 877759506, -1361615043, -1095679653
];
pub const MONSTER_CLASS: [i32; 8] = [-1116401495, 1156629411, -1116399479, 1156631427, -290620106, 704942064, -1274089237, 746034087];
pub const VILLAGER: i32 = 499211320;
pub const ENCHANTER: i32 = -631685449;
pub const MAGE_CANNON: i32 = 1398652429;
pub const LUEUR_CLASS: [i32; 3] = [-1369632991, -1369626630, 185671037];
pub const ENEMY_ONLY: [i32; 5] = [1367578960, 689554073, 1463244270, 2021853286, 1445776173];

pub const FEMALE_CLASS: [i32; 21] = [
    -1165634998, 1133576057, 1848240617,
    748907755, -1955176032, 5510888,
    -910371360, 1977191031, 1982073595,
    7727229, -1536732910, -1406772370,
    1499787884, 185670709, -1998645787,
    30291080, -1028496122, 229381663,
    742712801, -1308218306, -1820313133,
];
pub const MALE_CLASS: [i32; 15] = [
    730392094, -121798307, -149285011,
    -362221162, 511515477, -1241492235,
    1766556981, -1517502902, 352107958,
    -1706110952, 1462565615, -974713853,
    185677222, 1942863689, 30291392,
];
#[derive(Clone, Copy, PartialEq)]
pub enum ClassTier {
    Base,
    Promoted,
    Special,
}
#[derive(Clone, Copy, PartialEq)]
pub enum ReclassType {
    Enemy,
    Recruitment(bool),
    PlayerSingle(bool),
    PlayerLockout(bool, bool),
    GenderSingle(bool),
    Assigned,
}
impl ClassTier {
    pub fn from_job(job: JobData) -> Self {
        if job.is_high() { Self::Promoted }
        else if job.get_max_level() > 20 || !job.has_high_jobs() { Self::Special }
        else { Self::Base }
    }
}
impl ReclassType {
    pub fn get_from_settings(recruitment: bool) -> Self {
        if DVCVariable::ClassMode.get_setting_value() == 6 { Self::Assigned }
        else {
            let mode = DVCVariable::ClassMode.get_value();
            match mode {
                1 => Self::Recruitment(true),
                2 => Self::PlayerSingle(recruitment),
                3|4 => Self::PlayerLockout(recruitment, mode == 4),
                5 => Self::GenderSingle(recruitment),
                6 => Self::Assigned,
                _ => Self::Recruitment(false)
            }
        }

    }
}
pub struct Job {
    pub hash: i32,
    pub tier: ClassTier,
    pub selectable: i32,
    pub n_selectable: i32,
    pub primary_kind: i32,
    pub style: engage::app::BattleStyle_Types,
    pub zero_diff_grow: bool,
    pub attr: SkillData_Attrs,
    pub cc: Vec<i32>,
}
impl Job {
    pub fn from_job(job_data: JobData) -> Self {
        let hash = job_data.hash();
        let tier = ClassTier::from_job(job_data);
        let equippable: Vec<_> = job_data.get_equipable_weapon_kinds().iter().map(|v| v.value as usize).collect();
        let mut primary_kind = 0;
        if equippable.len() == 1 { primary_kind = equippable[0] as i32; }
        else {
            let levels = job_data.weapon_levels();
            if let Some(x) = job_data.weapons().iter().enumerate()
                .filter(|(i, v)| *v == 1 && *i < 9).map(|(v, _)| (v, levels.get(v).value))
                .max_by(|a, b| a.1.cmp(&b.1))
                .map(|(v, _)| v) { primary_kind = x as i32; }
            else if let Some(x) =
                equippable.iter().filter(|s| **s < 9 && **s > 0)
                    .map(|v| (*v, levels.get(*v).value))
                    .max_by(|a, b| a.1.cmp(&b.1))
                    .map(|(v, _)| v) { primary_kind = x as i32; }
        }
        let diff_l = job_data.get_diff_grow_lunatic();
        let zero_diff_grow = diff_l.is_zero();
        if !MONSTER_CLASS.contains(&hash) {
            let diff_n = job_data.get_diff_grow_normal();
            if diff_n.is_zero() {
                diff_n.set(1, -15);
                diff_n.set(5, -20);
                diff_n.set(6, -15);
                diff_n.set(7, -20);
            }
        }

        let style = job_data.get_style();
        let attr =  job_data.get_attrs();
        if job_data.hash() == 0 || job_data.get_jid().to_string().starts_with("JID_紋章士_"){
            Self {
                tier, hash, n_selectable: 0, selectable: 0,
                cc: vec![], style, attr, primary_kind, zero_diff_grow,
            }
        }
        else {
            let (selectable, n_selectable) = job_data.get_selectable_weapon_mask();
            let selectable = to_opt(selectable).map(|v| v.m_value()).unwrap_or(0);
            let mut cc = vec![];
            if tier == ClassTier::Base {
                cc = job_data.get_high_jobs().iter().map(|j| j.hash()).collect();
            }
            else if tier == ClassTier::Promoted {
                cc = JobData::get_list()
                    .iter().filter(|s| s.is_low() && s.has_high_jobs())
                    .filter(|x| x.get_high_jobs().iter().any(|v| v.hash() == hash))
                    .map(|v| v.hash())
                    .collect();
            }
            Self {
                selectable,
                tier, hash, n_selectable,
                cc, style, attr, primary_kind, zero_diff_grow,
            }
        }
    }

    pub fn get(&self) -> JobData { JobData::try_get_from_hash(self.hash) }
    pub fn match_aptitude(&self, apt: i32) -> i32 {
        if self.n_selectable == 0 {
            if self.get().weapons().iter().enumerate().any(|v| (1 << v.0) & apt != 0 && v.1 == 1) { 150 } else { 0 }
        }
        else {
            let mut count = 0;
            for x in 1..9 {
                if ((apt & (1 << x)) & self.selectable) != 0 { count += 1; }
            }
            if count < self.n_selectable { 0 }
            else { count * 100 }
        }
    }
    pub fn update_style(&self, style: Option<i32>){
        let job = self.get();
        if let Some(style) = style { job.set_style(engage::app::BattleStyle_Types{value: style}); } else { job.set_style(self.style); }
    }
    pub fn update_attr(&self, random: Option<Random_2>) {
        let job = self.get();
        if let Some(random) = random.as_ref() {
            let mut attr = 0;
            let mut rate = 50;
            while random.get_value_2(100) < rate {
                attr = 2 << random.get_value_2(5);
                rate = rate >> 1;
            }
            job.set_attrs(SkillData_Attrs{value: attr});
        }
        else { job.set_attrs(self.attr); }
    }
}
pub struct JobDataBase { pub jobs: Vec<Job>, }
impl JobDataBase {
    pub fn is_monster_class(unit: Unit) -> bool {
        let job = unit.get_person().get_job().hash();
        MONSTER_CLASS.contains(&job)
    }
    pub fn is_custom_class(job: JobData) -> bool {
        let hash = job.hash();
        !JOB_HASH.contains(&hash)
    }
    pub fn can_unit_reclass(job: JobData, female: bool, high_class: bool, player: bool, emblem: bool) -> bool {
        let hash = job.hash();
        if hash == VILLAGER || ((hash == ENCHANTER || hash == MAGE_CANNON) && DVCVariables::has_dlc()) || (Self::is_custom_class(job) && !DVCFlags::CustomClass.get_value()) { false } else {
            let job_flags = job.get_flag().m_value();
            let gender_met = (female && ((job_flags & 16) == 0)) || (!female && (job_flags & 4 == 0));
            let job_high = job.is_high() || !job.has_high_jobs();
            if let Some(pos) = MONSTER_CLASS.iter().position(|&v| v == hash) {
                player && !emblem && (
                    (pos < 2 && DVCVariables::is_main_chapter_complete(11)) ||
                        (pos < 6 && DVCVariables::is_main_chapter_complete(16) && DVCVariables::has_dlc())
                )
            } else {
                let flag_check = gender_met && (job_flags & 3 == 3);
                let tier = (high_class == job_high) || (!high_class == job.is_low());
                flag_check && tier && !job.get_jid().to_string().contains("_紋章士_")
            }
        }
    }
    pub fn init() -> Self {
        println!("Initializing Job BaseData: {}", JobData::get_count());
        JobData::get_list().iter().filter(|x| !JOB_HASH.contains(&x.hash()))
            .for_each(|x| {
                let flag = x.get_flag().m_value();
                if flag & 3 != 0 {
                    x.get_flag().set_m_value(if x.get_unit_icon_id_f().is_null() { 31 } else if x.get_unit_icon_id_m().is_null() { 15 } else { 11 });
                }
            });

        LUEUR_CLASS.iter()
            .flat_map(|j| to_opt(JobData::try_get_from_hash(*j)))
            .for_each(|job|{ job.get_flag().set_m_value(3);});

        JobData::get_list().iter().filter(|j| j.get_jid().to_rust_string().contains("JID_紋章士_"))
            .for_each(|j|{ j.get_flag().set_m_value(0); });

        ENEMY_ONLY.iter().chain(MONSTER_CLASS.iter()).flat_map(|j| to_opt(JobData::try_get_from_hash(*j)))
            .for_each(|job|{ job.get_flag().set_m_value(0); });

        FEMALE_CLASS.iter().flat_map(|j| to_opt(JobData::try_get_from_hash(*j)))
            .for_each(|job|{ job.get_flag().set_m_value(15); });

        MALE_CLASS.iter().flat_map(|j| to_opt(JobData::try_get_from_hash(*j)))
            .for_each(|job|{ job.get_flag().set_m_value(27); });

        Self { jobs: JobData::get_list().iter().enumerate().filter(|i| i.0 > 1).map(|j| Job::from_job(j.1)).collect() }
    }
    pub fn get_by_hash(&self, hash: i32) -> Option<&Job> { self.jobs.iter().find(|j| j.hash == hash) }
    pub fn get_reclass_job(&self, unit: Unit, job: JobData, class_tier: ClassTier) -> Option<JobData> {
        let hash = job.hash();
        let j = self.jobs.iter().find(|j| j.hash == hash)?;
        let apt = unit.get_person().get_aptitude().m_value();
        let sub_apt = unit.get_person().get_sub_aptitude().m_value();
        j.cc.iter()
            .flat_map(|v| self.get_by_hash(*v).filter(|j| j.tier == class_tier))
            .map(|j| (j, j.match_aptitude(apt)))
            .max_by(|a, b| a.1.cmp(&b.1))
            .map(|a| a.0.get())
            .or_else(||
                j.cc.iter()
                    .flat_map(|v| self.get_by_hash(*v).filter(|j| j.tier == class_tier))
                    .map(|j| (j, j.match_aptitude(sub_apt)))
                    .max_by(|a, b| a.1.cmp(&b.1))
                    .map(|a| a.0.get())
            )
    }
    pub fn get() -> &'static Self { &GameData::get().job_db }
    pub fn update_styles(&self) {
        let rng = DVCVariables::get_rng();
        let mode = if DVCFlags::RandomEnable.get_value() { DVCVariable::BattleStyles.get_value() } else { 0 };
        match mode {
            1 => { self.jobs.iter().for_each(|job| { job.update_style(Some(rng.get_value_2(8) + 1)); }); },
            2 => { self.jobs.iter().for_each(|job| { job.update_style(Some(0)); }); },
            _ => { self.jobs.iter().for_each(|j| { j.update_style(None); }); }
        }
        Self::update_job_skills();
    }
    pub fn update_job_skills() {
        JobData::get_list().iter().for_each(|job| {
            let mask_skills = job.get_mask_skill();
            mask_skills.clear();
            let skills = job.get_skills();
            if !skills.is_null() {
                skills.iter()
                    .flat_map(|sid| to_opt(SkillData::get(sid)))
                    .for_each(|skill| { mask_skills.add_2(skill, SkillData_Categorys::job(), 0); });
            }
            let skills = engage::app::BattleStyle::get_skills(job.get_style());
            if !skills.is_null() {
                skills.iter()
                    .flat_map(|sid| to_opt(SkillData::get(sid)))
                    .for_each(|skill| { mask_skills.add_2(skill, SkillData_Categorys::job(), 0); });
            }
        })
    }
    pub fn get_base_classes(job: JobData) -> Vec<i32> {
        if let Some(job) = JobDataBase::get().get_by_hash(job.hash()).filter(|p| p.tier == ClassTier::Promoted) {
            job.cc.clone()
        }
        else { vec![] }
    }
    pub fn get_all_relational(job: JobData) -> Vec<i32> {
        let db = JobDataBase::get();
        if job.is_low() {
            let mut class = db.get_by_hash(job.hash()).map(|v| v.cc.clone()).unwrap_or(vec![]);
            let demotes: Vec<i32> = class.iter()
                .flat_map(|&c| db.get_by_hash(c))
                .flat_map(|c| c.cc.iter())
                .map(|hash| *hash)
                .collect();
            class.extend(demotes.into_iter());
            class
        }
        else {
            let mut class = Self::get_base_classes(job);
            let promotes: Vec<i32> = class.iter()
                .flat_map(|&c| db.get_by_hash(c))
                .flat_map(|c| c.cc.iter())
                .map(|hash| *hash)
                .collect();
            class.extend(promotes.into_iter());
            class
        }
    }
    pub fn update_attr(&self) {
        let rng = if DVCFlags::RandomClassAttrs.get_value() { Some(DVCVariables::get_rng()) } else { None };
        self.jobs.iter().for_each(|j| j.update_attr(rng));
    }
    pub fn reset(&self) {
        self.jobs.iter().for_each(|j| { j.update_style(None); });
        Self::update_job_skills();
    }
}