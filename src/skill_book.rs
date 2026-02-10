use dioxus::signals::{Signal, WritableExt};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, BufWriter};
use std::path::Path;
use std::collections::BTreeMap;


#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SkillBook {
    pub loc: String,
    pub detail: String,
    pub has: bool,
}

impl std::default::Default for SkillBook {
    fn default() -> Self {
        return SkillBook { loc: "".to_string(), detail: "".to_string(), has: false }
    }
}

pub fn get_read_count(list: &Vec<SkillBook>) -> usize {
    list.iter().filter(|s| s.has).count()
}

pub fn get_max_skill_level(list: &Vec<SkillBook>) -> u8 {
    let not_read = list.iter().filter(|s| !s.has).count();
    100 - 4*(not_read) as u8
}



pub type SkillMap = BTreeMap<String, Vec<SkillBook>>;

pub fn load_or_initialize_map() -> io::Result<SkillMap> {
    let path = Path::new("skill_map.yml");
    if path.exists() {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        serde_yml::from_reader(reader).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    } else {
        let map = SkillMap::new();
        Ok(map)
    }
}

pub fn save_map(map: &SkillMap) -> io::Result<()> {
    let path = Path::new("skill_map.yml");
    let file = OpenOptions::new().write(true).create(true).truncate(true).open(path)?;
    let writer = BufWriter::new(file);
    serde_yml::to_writer(writer, map).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub fn toggle_checked(mut skill_map: Signal<SkillMap>, book: &String, index: usize) {
    let mut writable_skill_map = skill_map.write();
    if let Some(list) = writable_skill_map.get_mut(book) {
        list[index].has = !list[index].has;
    }
}