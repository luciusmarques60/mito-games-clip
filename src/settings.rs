use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: i32, pub accent: i32, pub motion: i32, pub volume: i32,
    pub sounds: bool, pub welcomed: bool, pub keys: [String; 4],
}
impl Default for Settings {
    fn default() -> Self { Self { theme: 0, accent: 0, motion: 65, volume: 80, sounds: false, welcomed: false, keys: ["d".into(), "l".into(), "i".into(), "s".into()] } }
}
fn path() -> PathBuf { std::env::var_os("LOCALAPPDATA").map(PathBuf::from).or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from)).or_else(||std::env::var_os("HOME").map(|p|PathBuf::from(p).join(".local/share"))).unwrap_or_else(std::env::temp_dir).join("ClipForge").join("settings-v4.json") }
pub fn validate_keys(keys: &[String;4]) -> bool {
    keys.iter().all(|k| k.len()==1 && k.as_bytes()[0].is_ascii_lowercase() && !["a","c","v","x","z","y"].contains(&k.as_str())) && (0..4).all(|i| (i+1..4).all(|j| keys[i]!=keys[j]))
}
impl Settings {
    pub fn load() -> Self {
        let mut s: Self = fs::read(path()).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or_default();
        s.theme=s.theme.clamp(0,2); s.accent=s.accent.clamp(0,5); s.motion=s.motion.clamp(0,100); s.volume=s.volume.clamp(0,100);
        if !validate_keys(&s.keys) {s.keys=Self::default().keys; } s
    }
    pub fn save(&self) -> Result<(),String> { let p=path(); fs::create_dir_all(p.parent().unwrap()).map_err(|e|e.to_string())?; let tmp=p.with_extension("tmp"); fs::write(&tmp,serde_json::to_vec_pretty(self).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?; fs::rename(tmp,p).map_err(|e|e.to_string()) }
}
#[cfg(test)] mod tests {use super::*; #[test] fn keys(){let mut s=Settings::default();assert!(validate_keys(&s.keys));s.keys[1]="d".into();assert!(!validate_keys(&s.keys));s.keys[1]="c".into();assert!(!validate_keys(&s.keys));}}
