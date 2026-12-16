//! Local library and low-resolution previews. No network access is needed here.
use crate::tools::{self, hidden};
use std::{collections::VecDeque, fs, io::{self, Read}, path::{Path, PathBuf}, process::{Child, Command, Stdio}, sync::mpsc::{self, Receiver}, thread, time::{Duration, Instant}};

pub const LIMIT: usize = 200;
pub const WIDTH: usize = 288;
pub const HEIGHT: usize = 162;
const BYTES: usize = WIDTH * HEIGHT * 4;
const PREVIEW_SECONDS: u64 = 30;

fn history_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir).join("ClipForge").join("library.json")
}
pub fn load() -> Result<VecDeque<String>, String> {
    let path = history_path();
    match fs::read(&path) {
        Ok(bytes) => { let mut files: VecDeque<String> = serde_json::from_slice(&bytes).map_err(|e| format!("Biblioteca inválida: {e}"))?; files.truncate(LIMIT); Ok(files) }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(VecDeque::new()),
        Err(e) => Err(format!("Falha lendo biblioteca: {e}")),
    }
}
pub fn save(files: &VecDeque<String>) -> Result<(), String> {
    let path = history_path();
    let parent = path.parent().ok_or("Pasta inválida")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temp = parent.join("library.json.tmp");
    fs::write(&temp, serde_json::to_vec(files).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    fs::rename(temp, path).map_err(|e| e.to_string())
}
pub fn is_audio(path: &Path) -> bool {
    matches!(path.extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase().as_str(), "mp3"|"m4a"|"aac"|"wav"|"flac"|"opus"|"ogg"|"alac"|"aiff"|"wma"|"mka")
}
// Require existing local files, absolute paths, and no external protocols.
fn local_file(path: &Path) -> Result<PathBuf, String> {
    let path = std::path::absolute(path).map_err(|e| format!("Arquivo indisponível: {e}"))?;
    if !path.is_file() { return Err("Não é um arquivo de mídia.".into()); }
    Ok(path)
}

fn render(ffmpeg: &Path, file: &Path) -> Result<Vec<u8>, String> {
    let path = local_file(file)?;
    let audio = is_audio(&path);
    let mut cmd = Command::new(ffmpeg);
    hidden(&mut cmd).args(["-hide_banner", "-loglevel", "error", "-nostdin", "-threads", "1", "-filter_threads", "1", "-protocol_whitelist", "file,pipe"]);
    if audio { cmd.args(["-t", "30"]); }
    cmd.arg("-i").arg(&path);
    if audio {
        cmd.args(["-filter_complex_threads", "1", "-filter_complex", "[0:a:0]aformat=channel_layouts=mono,showwavespic=s=288x162:colors=0xff8c25,format=rgba[out]", "-map", "[out]"]);
    } else {
        // Fit both portrait and landscape into a fixed texture without distortion.
        cmd.args(["-map", "0:v:0", "-vf", "scale=288:162:force_original_aspect_ratio=decrease,pad=288:162:(ow-iw)/2:(oh-ih)/2:color=0x141414,setsar=1"]);
    }
    cmd.args(["-frames:v", "1", "-an", "-sn", "-threads", "1", "-c:v", "rawvideo", "-pix_fmt", "rgba", "-f", "rawvideo", "pipe:1"])
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = cmd.spawn().map_err(|e| format!("FFmpeg: {e}"))?;
    let stdout = child.stdout.take().ok_or("Saída indisponível")?;
    let reader = thread::spawn(move || { let mut bytes = Vec::with_capacity(BYTES); stdout.take((BYTES + 1) as u64).read_to_end(&mut bytes).map(|_| bytes) });
    let deadline = Instant::now() + Duration::from_secs(20);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(40)),
            _ => { let _ = child.kill(); let _ = child.wait(); let _ = reader.join(); return Err("Tempo limite da miniatura / erro de leitura.".into()); }
        }
    };
    let pixels = reader.join().map_err(|_| "Falha na leitura da miniatura")?.map_err(|e| e.to_string())?;
    if !status.success() || pixels.len() != BYTES { return Err("Não foi possível gerar a prévia desta mídia.".into()); }
    Ok(pixels)
}
pub type RenderResult = (String, Result<Vec<u8>, String>);
pub fn start_render(ffmpeg: PathBuf, file: String) -> Receiver<RenderResult> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || { let result = render(&ffmpeg, Path::new(&file)); let _ = tx.send((file, result)); });
    rx
}

pub struct Player { child: Child, pub file: String, started: Instant }
impl Player {
    pub fn start(file: &str, volume: u32) -> Result<Self, String> {
        let path = local_file(Path::new(file))?;
        let ffplay = tools::find("ffplay").ok_or("FFplay ausente. Instale a distribuição completa do FFmpeg.")?;
        let mut cmd = Command::new(ffplay);
        hidden(&mut cmd).args(["-hide_banner", "-loglevel", "error", "-nodisp", "-autoexit", "-vn", "-protocol_whitelist", "file,pipe", "-t", "30", "-volume"]).arg(volume.min(100).to_string()).arg("-i").arg(path)
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let child = cmd.spawn().map_err(|e| format!("FFplay: {e}"))?;
        Ok(Self { child, file: file.to_owned(), started: Instant::now() })
    }
    pub fn fraction(&self) -> f32 { (self.started.elapsed().as_secs_f32() / PREVIEW_SECONDS as f32).clamp(0.0, 1.0) }
    pub fn poll(&mut self) -> Result<bool, String> {
        match self.child.try_wait() {
            Ok(None) if self.started.elapsed() < Duration::from_secs(45) => Ok(false),
            Ok(None) => Err("A reprodução excedeu o tempo limite.".into()),
            Ok(Some(status)) if status.success() => Ok(true),
            Ok(Some(status)) => Err(format!("Falha de áudio ({status}). Verifique o arquivo e o dispositivo de som.")),
            Err(e) => Err(e.to_string()),
        }
    }
}
impl Drop for Player { fn drop(&mut self) { if matches!(self.child.try_wait(), Ok(None)) { let _ = self.child.kill(); let _ = self.child.wait(); } } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn recognizes_audio() { assert!(is_audio(Path::new("a.MP3"))); assert!(is_audio(Path::new("a.m4a"))); assert!(!is_audio(Path::new("a.mp4"))); }
    #[test] fn rejects_missing_file() { assert!(local_file(Path::new("missing-file-clipforge-test-239832.mp4")).is_err()); }
    #[test] fn history_round_trip() { let files = VecDeque::from(["C:\\Vídeos\\a.mp4".to_string(), "D:\\música\\b.mp3".to_string()]); let bytes = serde_json::to_vec(&files).unwrap(); assert_eq!(serde_json::from_slice::<VecDeque<String>>(&bytes).unwrap(), files); }
}
