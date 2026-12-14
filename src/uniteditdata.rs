use std::fs;
use std::fs::{read_dir, read_to_string, DirEntry};
use std::sync::OnceLock;
use engage::{
    app::{stream_2::*, Capability, CapabilitySbyte, IBitField32, ICapabilityBase_1Methods, IPersonDataMethods, ISkillArray, ISkillArrayMethods, IStructBase, IStructData_1Methods, ITerrainData_2Methods, JobData, PersonData, SaveData, SkillArray, WeaponMask},
    Mess,
    prelude::Object,
    unity_engine::Color
};
use outfit_core::{LoadResult, PlayerOutfitData, UnitAssetData, UnitAssetLoadData};
use unity::{Array, Cast, ClassIdentity, FromIlInstance, Il2CppString};
use crate::dvc::PersonPool;
use crate::utils::{il2str, to_opt};

pub static UNITEDIT: OnceLock<Vec<UnitEditData>> = OnceLock::new();

#[unity::inject(namespace="", name="UnitEditData", parent=Object)]
pub struct UnitEditData {
    pub person: PersonData,
    pub job: JobData,
    pub name: Il2CppString,
    pub skill: SkillArray,
    pub limit: CapabilitySbyte,
    pub offset: CapabilitySbyte,
    pub grow: Capability,
    pub apt: i32,
    pub sub_apt: i32,
    pub level: i32,
    pub internal_level: i32,
    pub asset_hash: Array::<i32>,
    pub scaling: Array::<f32>,
    pub colors: Array::<Color>,
    pub asset_hash_f: Array::<i32>,
    pub scaling_f: Array::<f32>,
    pub colors_f: Array::<Color>,
}
impl UnitEditData {
    pub const INPUT_DIR: &'static str = "sd:/engage/custom/";
    pub const VERSION: i32 = 1;
    const N_ASSETS: usize = 18;
    const N_SCALE_COLOR: usize = 16;
    pub fn initialize() {
        UNITEDIT.get_or_init(||
            PersonPool::PIDS.iter().map(|pid|{
                let person = PersonData::get(format!("PID_{}", pid).into());
                Self::new(person)
            }).collect::<Vec<_>>()
        );
    }
    pub fn get_list() -> &'static Vec<UnitEditData> {
        UNITEDIT.get_or_init(||
            PersonPool::PIDS.iter().map(|pid|{
                let person = PersonData::get(format!("PID_{}", pid).into());
                Self::new(person)
            }).collect::<Vec<_>>()
        )
    }
    pub fn try_load_from_file(file: &DirEntry) -> bool {
        if let Ok(file) = fs::read(file.path()) {
            let data = Array::<u8>::from(file);
            let stream = Stream_2::new_3(data);
            let count = stream.read_int();
            if count != 41 { false }
            else {
                let d = Self::new(PersonData::get_2(1));
                for _ in 0..count {
                    if !d.read_from_stream(stream) { return false; }
                }
                true
            }
        }
        else { false }
    }
    pub fn get_file_list() -> Vec<String> {
        let path = std::path::Path::new(Self::INPUT_DIR);
        let mut list = Vec::new();
        if let Ok(dir) = read_dir(path) {
            list = dir.filter_map(|f| f.ok().filter(|f| f.path().is_file() && Self::try_load_from_file(f)))
                .map(|f| f.path().file_name().unwrap().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        }
        list
    }
    pub fn set_appearance_data_from_unit(self, data: &UnitAssetData){
        self.init_assets();
        let scaling = self.scaling();
        let colors = self.colors();
        let asset_hash = self.asset_hash();
        for i in 0..2 {
            let ii = 6*i;
            asset_hash.set(ii, data.profile[i].ubody);
            asset_hash.set(ii+1, data.profile[i].uhead);
            asset_hash.set(ii+2, data.profile[i].uhair);
            for j in 0..3 { asset_hash.set(ii+3+j, data.profile[i].acc[j]) };
        }
        for i in 0..4 { asset_hash.set(12+i, data.profile[0].aoc[i]) }
        asset_hash.set(16, data.profile[0].rig);
        asset_hash.set(17, data.profile[0].voice);
        for i in 0..Self::N_SCALE_COLOR {
            let s = data.profile[0].scale[i] & 1023;
            if s > 0 && s < 1000 {
                let v = (s as f32) * 0.001;
                scaling.set(i, v);
            }
            else { scaling.set(i, 1.0); }
        }
        for i in 0..Self::N_SCALE_COLOR {
            let c = data.profile[0].colors[i].get_f32();
            colors.set(i, Color{r: c[0], g: c[1], b: c[2], a: 1.0})
        }
    }
    pub fn get_appearance_data(self, is_alt: bool) -> (Array::<i32>, Array::<f32>, Array::<Color>) {
        if is_alt { (self.asset_hash(), self.scaling(), self.colors()) }
        else {
            (self.asset_hash_f(), self.scaling_f(), self.colors_f())
        }
    }
    pub fn set_appearance_from_profile(self, is_alt: bool, profile: &PlayerOutfitData, hub: Option<&PlayerOutfitData>) {
        let (asset_hash, scaling, colors) = self.get_appearance_data(is_alt);
        asset_hash.set(0, profile.ubody);
        asset_hash.set(1, profile.uhead);
        asset_hash.set(2, profile.uhair);
        for j in 0..3 { asset_hash.set(3+j, profile.acc[j]); };
        if let Some(hub) = hub {
            asset_hash.set(6, hub.ubody);
            asset_hash.set(7, hub.uhead);
            asset_hash.set(8, hub.uhair);
            for j in 0..3 { asset_hash.set(8+j, hub.acc[j]); };
        }
        for i in 0..4 { asset_hash.set(12+i, profile.aoc[i]); }
        asset_hash.set(16, profile.rig);
        asset_hash.set(17, profile.voice);
        for i in 0..Self::N_SCALE_COLOR {
            let s = profile.scale[i] & 1023;
            if s > 0 && s < 1000 {
                let v = (s as f32) * 0.001;
                scaling.set(i, v);
            }
            else { scaling.set(i, 1.0); }
        }
        for i in 0..Self::N_SCALE_COLOR {
            let c = profile.colors[i].get_f32();
            colors.set(i, Color{r: c[0], g: c[1], b: c[2], a: 1.0})
        }
    }
    pub fn reset_all() { Self::get_list().iter().for_each(|d| d.reset()); }
    pub fn save(filename: Il2CppString) {
        let list = Self::get_list();
        let stream = Stream_2::new_2(0x4000);
        stream.write_int(Self::VERSION);
        list.iter().for_each(|s| { s.serialize(stream); });
        let pos = stream.get_position();
        let path = format!("sd:/engage/custom/{}", filename);
        SaveData::write_async(path.into(), 0, stream.get_m_buffer(), pos, true);
    }
    pub fn load(filename: Il2CppString) {
        if let Some(file) = fs::read(format!("sd:/engage/custom/{}", filename)).ok(){
            let list = Self::get_list();
            let data = Array::<u8>::from_slice(&file).unwrap();
            let stream = Stream_2::new_3(data);
            let _version = stream.read_int();
            list.iter().for_each(|s| { s.read_from_stream(stream); });
        }
    }
    pub fn get(person: PersonData) -> Option<UnitEditData> { Self::get_list().iter().find(|v| v.person().hash() == person.hash()).cloned() }
    pub fn initialize_person(self, person_data: PersonData) {
        self.set_skill(SkillArray::new_2(person_data.get_common_skills()));
        self.set_person(person_data);
        self.set_job(person_data.get_job());
        self.set_level(person_data.get_level() as i32);
        self.set_internal_level(person_data.get_internal_level() as i32);
        self.set_apt(person_data.get_aptitude().m_value());
        self.set_sub_apt(person_data.get_sub_aptitude().m_value());
        self.set_job(person_data.get_job());
        self.set_name(Mess::get(person_data.get_name()));
        if self.limit().is_null() { self.set_limit(CapabilitySbyte::new(0)); }
        if self.offset().is_null() { self.set_offset(CapabilitySbyte::new(0)); }
        if self.grow().is_null() { self.set_grow(Capability::new(0)); }
        self.init_assets();
        let limit = self.limit();
        let offset = self.offset();
        let grow = self.grow();
        let p_limit = person_data.get_limit();
        let p_offset = person_data.get_offset_n();
        let p_grow = person_data.get_grow();
        for i in 0..11 {
            limit.set(i, p_limit.get(i));
            grow.set(i, p_grow.get(i));
            offset.set(i, p_offset.get(i));
        }
        self.set_limit(limit);
        self.set_offset(offset);
        self.set_grow(grow);
    }
    pub fn init_assets(self) {
        if self.scaling().is_null() {
            let scaling = Array::<f32>::new(f32::class().raw(), Self::N_SCALE_COLOR).unwrap();
            for i in 0..Self::N_SCALE_COLOR { scaling.set(i, 1.0); }
            self.set_scaling(scaling);
        }
        if self.colors().is_null() {
            let colors = Array::<Color>::new(Color::class().raw(), Self::N_SCALE_COLOR).unwrap();
            for i in 0..Self::N_SCALE_COLOR { colors.set(i, Color{r: 0.0, g: 0.0, b: 0.0, a: 1.0}); }
            self.set_colors(colors);
        }
        if self.asset_hash().is_null() {
            let asset_hash = Array::<i32>::new(i32::class().raw(), Self::N_ASSETS).unwrap();
            for i in 0..Self::N_ASSETS { asset_hash.set(i, 0); }
            self.set_asset_hash(asset_hash);
        }
        if self.scaling_f().is_null() {
            let scaling = Array::<f32>::new(f32::class().raw(), Self::N_SCALE_COLOR).unwrap();
            for i in 0..Self::N_SCALE_COLOR { scaling.set(i, 1.0); }
            self.set_scaling(scaling);
        }
        if self.colors_f().is_null() {
            let colors = Array::<Color>::new(Color::class().raw(), Self::N_SCALE_COLOR).unwrap();
            for i in 0..Self::N_SCALE_COLOR { colors.set(i, Color{r: 0.0, g: 0.0, b: 0.0, a: 1.0}); }
            self.set_colors(colors);
        }
        if self.asset_hash_f().is_null() {
            let asset_hash = Array::<i32>::new(i32::class().raw(), Self::N_ASSETS).unwrap();
            for i in 0..Self::N_ASSETS { asset_hash.set(i, 0); }
            self.set_asset_hash(asset_hash);
        }
    }
    pub fn new(person_data: PersonData) -> Self {
        let data = Self::instantiate().unwrap();
        data.initialize_person(person_data);
        data
    }
    pub fn reset(self) {
        let person = self.person();
        if !person.is_null(){ self.initialize_person(person); }
    }
    pub fn read_from_stream(self, stream: Stream_2) -> bool {
        if stream.read_begin(Self::VERSION) {
            let person = PersonData::try_get_from_hash(stream.read_int());
            self.initialize_person(person);
            let job = JobData::try_get_from_hash(stream.read_int());
            if !job.is_null() { self.set_job(job); }
            let level = stream.read_int();
            if level > 0 { self.set_level(level); }
            let internal_level = stream.read_int();
            self.set_internal_level(internal_level);
            let apt = stream.read_int();
            let sub_apt = stream.read_int();
            self.set_apt(apt);
            self.set_sub_apt(sub_apt);
            let name = stream.read_string();
            if il2str(name).is_some_and(|v| v != "null") { self.set_name(name); }
            self.skill().deserialize(stream);
            self.offset().deserialize(stream);
            self.grow().deserialize(stream);
            self.limit().deserialize(stream);
            let range = 1 + ((person.hash() == PersonPool::LUEUR) as i32);
            for i in 0..range {
                let (hashes, scaling, colors) = self.get_appearance_data(i == 1);
                for i in 0..Self::N_ASSETS{ hashes.set(i, stream.read_int()); }
                for i in 0..Self::N_SCALE_COLOR {
                    let v = (stream.read_short() as f32) * 0.01;
                    scaling.set(i, v);
                }
                for i in 0..Self::N_SCALE_COLOR {
                    let r = (stream.read_byte() as f32) / 255.0;
                    let g = (stream.read_byte() as f32) / 255.0;
                    let b = (stream.read_byte() as f32) / 255.0;
                    colors.set(i, Color{r, g, b, a: 1.0});
                }
            }
            stream.read_end(false);
            true
        }
        else {
            stream.read_end(false);
            false
        }
    }
    pub fn serialize(self, stream: Stream_2) {
        stream.write_begin(Self::VERSION);
        let person_hash = to_opt(self.person()).map(|p| p.hash()).unwrap_or(0);
        stream.write_int(to_opt(self.person()).map(|p| p.hash()).unwrap_or(0));
        stream.write_int(to_opt(self.job()).map(|p| p.hash()).unwrap_or(0));
        stream.write_int(self.level());
        stream.write_int(self.internal_level());
        stream.write_int(self.apt());
        stream.write_int(self.sub_apt());
        if self.name().is_null() { stream.write_string("null".into()); } else { stream.write_string(self.name()); }
        self.skill().serialize(stream);
        self.offset().serialize(stream);
        self.grow().serialize(stream);
        self.limit().serialize(stream);
        let range = 1 + ((person_hash == PersonPool::LUEUR) as i32);
        for i in 0..range {
            let (hashes, scaling, colors) = self.get_appearance_data(i == 1);
            for i in 0..Self::N_ASSETS { stream.write_int(hashes.get(i)); }
            for i in 0..Self::N_SCALE_COLOR {
                let v = scaling.get(i);
                if v <= 0.0 || v >= 10.0 { stream.write_short(100i16); }
                else { stream.write_short((v * 100.0) as i16); }
            }
            for i in 0..Self::N_SCALE_COLOR {
                let c = colors.get(i);
                let r = if c.r >= 1.0 { 255 } else if c.r <= 0.0 { 0 } else { (c.r * 255.0) as u8 };
                let g = if c.g >= 1.0 { 255 } else if c.g <= 0.0 { 0 } else { (c.g * 255.0) as u8 };
                let b = if c.b >= 1.0 { 255 } else if c.b <= 0.0 { 0 } else { (c.b * 255.0) as u8 };
                stream.write8(r);
                stream.write8(g);
                stream.write8(b);
            }
        }
        stream.write_end();
    }
}

