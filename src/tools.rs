use std::{env, ffi::OsString, path::{Path, PathBuf}, process::Command};

pub fn hidden(command: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    command
}

fn file_name(name: &str) -> OsString {
    if cfg!(windows) { format!("{name}.exe").into() } else { name.into() }
}

pub fn find(name: &str) -> Option<PathBuf> {
    let filename = file_name(name);
    let mut dirs = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("tools"));
            dirs.push(parent.to_path_buf());
        }
    }
    #[cfg(target_os="linux")]
    if let Some(home)=env::var_os("HOME") { let home=PathBuf::from(home); dirs.push(home.join(".local/bin")); dirs.push(home.join(".deno/bin")); }
    if let Some(path) = env::var_os("PATH") { dirs.extend(env::split_paths(&path)); }
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        let local = PathBuf::from(local);
        dirs.push(local.join("Microsoft/WinGet/Links"));
        dirs.push(local.join("Microsoft/WindowsApps"));
    }
    if let Some(home) = env::var_os("USERPROFILE") {
        dirs.push(PathBuf::from(home).join(".deno/bin"));
    }
    dirs.into_iter().filter(|p| p.is_absolute())
        .map(|p| p.join(&filename)).find(|p| p.is_file())
}

#[derive(Clone, Debug, Default)]
pub struct Tools {
    pub yt: Option<PathBuf>,
    pub ffmpeg: Option<PathBuf>,
    pub ffprobe: Option<PathBuf>,
    pub deno: Option<PathBuf>,
}
impl Tools {
    pub fn detect() -> Self {
        Self { yt: find("yt-dlp"), ffmpeg: find("ffmpeg"), ffprobe: find("ffprobe"), deno: find("deno") }
    }
    pub fn ready(&self) -> bool { self.yt.is_some() && self.ffmpeg.is_some() && self.ffprobe.is_some() }
    pub fn child_path(&self) -> OsString {
        // Explicitly expose portable tool locations to yt-dlp and FFmpeg.
        let mut dirs: Vec<PathBuf> = [&self.deno, &self.ffmpeg, &self.ffprobe, &self.yt]
            .into_iter().filter_map(|p| p.as_ref()?.parent().map(Path::to_path_buf)).collect();
        if let Some(old) = env::var_os("PATH") { dirs.extend(env::split_paths(&old)); }
        env::join_paths(dirs).unwrap_or_else(|_| env::var_os("PATH").unwrap_or_default())
    }
}

pub fn default_folder() -> PathBuf {
    env::var_os("USERPROFILE").or_else(|| env::var_os("HOME"))
        .map(PathBuf::from).unwrap_or_else(env::temp_dir).join("Downloads")
}

pub fn open_folder(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)] let mut cmd = Command::new("explorer.exe");
    #[cfg(not(windows))] let mut cmd = Command::new("xdg-open");
    cmd.arg(path).spawn()?;
    Ok(())
}

pub fn open_media(path: &Path) -> std::io::Result<()> {
    let path = std::path::absolute(path)?;
    #[cfg(windows)] let mut cmd = Command::new("explorer.exe");
    #[cfg(not(windows))] let mut cmd = Command::new("xdg-open");
    cmd.arg(path).spawn()?;
    Ok(())
}

#[cfg(target_os="linux")]
pub fn component_script()->Option<PathBuf>{
    let mut candidates=Vec::new();
    if let Some(appdir)=env::var_os("APPDIR"){candidates.push(PathBuf::from(appdir).join("usr/share/mito-games-clip/Componentes.sh"));}
    if let Ok(exe)=env::current_exe(){if let Some(dir)=exe.parent(){candidates.push(dir.join("Componentes.sh"));}}
    candidates.push(PathBuf::from("/usr/share/mito-games-clip/Componentes.sh"));
    candidates.into_iter().find(|p|p.is_file())
}
