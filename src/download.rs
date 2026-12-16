use crate::tools::{hidden, Tools};
use std::{
    io::{BufRead, BufReader, Read},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, mpsc::{self, Sender}, Arc},
    thread,
    time::Duration,
};
pub use crate::source::{identify_url, validate_url};
#[cfg(test)] use crate::source::Platform;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoFormat { Mp4, Mkv, Webm, Mov, Avi, Flv }
impl VideoFormat {
    pub const ALL: [Self; 6] = [Self::Mp4, Self::Mkv, Self::Webm, Self::Mov, Self::Avi, Self::Flv];
    pub fn ext(self) -> &'static str { match self { Self::Mp4 => "mp4", Self::Mkv => "mkv", Self::Webm => "webm", Self::Mov => "mov", Self::Avi => "avi", Self::Flv => "flv" } }
    pub fn label(self) -> &'static str { match self { Self::Mp4 => "MP4 · uso geral", Self::Mkv => "MKV · flexível", Self::Webm => "WebM · web", Self::Mov => "MOV · edição", Self::Avi => "AVI · legado", Self::Flv => "FLV · legado" } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioFormat { Mp3, M4a, Aac, Wav, Flac, Opus, Vorbis, Alac }
impl AudioFormat {
    pub const ALL: [Self; 8] = [Self::Mp3, Self::M4a, Self::Aac, Self::Wav, Self::Flac, Self::Opus, Self::Vorbis, Self::Alac];
    pub fn arg(self) -> &'static str { match self { Self::Mp3 => "mp3", Self::M4a => "m4a", Self::Aac => "aac", Self::Wav => "wav", Self::Flac => "flac", Self::Opus => "opus", Self::Vorbis => "vorbis", Self::Alac => "alac" } }
    pub fn label(self) -> &'static str { match self { Self::Mp3 => "MP3 · uso geral", Self::M4a => "M4A · compacto", Self::Aac => "AAC · compacto", Self::Wav => "WAV · PCM", Self::Flac => "FLAC · sem perdas", Self::Opus => "Opus · compacto", Self::Vorbis => "OGG · Vorbis", Self::Alac => "ALAC · sem perdas" } }
    pub fn lossless(self) -> bool { matches!(self, Self::Wav | Self::Flac | Self::Alac) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality { Best, Uhd, Qhd, FullHd, Hd, Sd, Low, DataSaver }
impl Quality {
    pub const ALL: [Self; 8] = [Self::Best, Self::Uhd, Self::Qhd, Self::FullHd, Self::Hd, Self::Sd, Self::Low, Self::DataSaver];
    pub fn label(self) -> &'static str { match self { Self::Best => "Melhor disponível", Self::Uhd => "2160p · 4K", Self::Qhd => "1440p · QHD", Self::FullHd => "1080p · Full HD", Self::Hd => "720p · HD", Self::Sd => "480p", Self::Low => "360p", Self::DataSaver => "240p" } }
    fn resolution(self) -> &'static str { match self { Self::Best => "best", Self::Uhd => "2160", Self::Qhd => "1440", Self::FullHd => "1080", Self::Hd => "720", Self::Sd => "480", Self::Low => "360", Self::DataSaver => "240" } }
    fn sort(self, format: VideoFormat) -> String {
        let mut fields = Vec::new();
        if self != Self::Best { fields.push(format!("res:{}", self.resolution())); } else { fields.push("res".into()); }
        // Prefer widely supported codecs in MP4/MOV, native web codecs in WebM.
        match format { VideoFormat::Mp4 | VideoFormat::Mov => fields.extend(["vcodec:h264".into(), "acodec:aac".into()]), VideoFormat::Webm => fields.extend(["vcodec:vp9".into(), "acodec:opus".into()]), _ => {} }
        fields.push("fps".into()); fields.join(",")
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioQuality { Best, K320, K192, K128, K96 }
impl AudioQuality {
    pub const ALL: [Self; 5] = [Self::Best, Self::K320, Self::K192, Self::K128, Self::K96];
    pub fn arg(self) -> &'static str { match self { Self::Best => "0", Self::K320 => "320K", Self::K192 => "192K", Self::K128 => "128K", Self::K96 => "96K" } }
    pub fn label(self) -> &'static str { match self { Self::Best => "Melhor qualidade", Self::K320 => "320 kbps", Self::K192 => "192 kbps", Self::K128 => "128 kbps", Self::K96 => "96 kbps" } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output { Video(VideoFormat, Quality), Audio(AudioFormat, AudioQuality) }
impl Output {
    fn profile(self) -> String { match self { Self::Video(f, q) => format!("{}-{}", f.ext(), q.resolution()), Self::Audio(f, q) => format!("{}-{}", f.arg(), if f.lossless() { "lossless" } else { q.arg() }) } }
}

#[derive(Clone, Debug)]
pub struct Request { pub url: String, pub folder: PathBuf, pub output: Output }
#[derive(Debug)]
pub enum Event { Progress { fraction: Option<f32>, detail: String }, Log(String), Saved(String), Finished(Result<(), String>), Cancelled }

pub fn build_command(req: &Request, tools: &Tools) -> Result<Command, String> {
    let url = validate_url(&req.url)?;
    if !tools.ready() { return Err("Instale yt-dlp, FFmpeg e FFprobe antes de baixar.".into()); }
    let yt = tools.yt.as_ref().ok_or("yt-dlp não encontrado.")?;
    let mut cmd = Command::new(yt);
    hidden(&mut cmd);
    #[cfg(target_os="linux")] { use std::os::unix::process::CommandExt; cmd.process_group(0); }
    cmd.env("PATH", tools.child_path()).env("PYTHONIOENCODING", "utf-8")
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .args(["--ignore-config", "--no-playlist", "--no-simulate", "--no-colors", "--newline", "--progress", "--progress-delta", "0.5", "--no-overwrites", "--windows-filenames", "--no-mtime", "--encoding", "utf-8", "--socket-timeout", "30", "--retries", "3", "--fragment-retries", "3", "--concurrent-fragments", "2", "--no-live-from-start", "--no-allow-unplayable-formats"])
        .args(["--progress-template", "download:CF_PROGRESS|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s"])
        .args(["--print", "after_move:CF_SAVED|%(filepath)s"])
        .arg("--paths").arg(&req.folder)
        .arg("--output").arg(format!("%(title).100B [%(id)s] [{}].%(ext)s", req.output.profile()));
    match req.output {
        Output::Audio(format, quality) => {
            cmd.args(["--format", "ba/b", "--extract-audio", "--audio-format", format.arg()]);
            if !format.lossless() { cmd.args(["--audio-quality", quality.arg()]); }
        }
        Output::Video(format, quality) => {
            cmd.args(["--format", "bv*+ba/b", "--format-sort-force", "--format-sort"]).arg(quality.sort(format));
            // MKV accepts a broad range of source codecs. Recode only if the
            // actual downloaded/merged container differs from the requested one.
            cmd.args(["--recode-video", format.ext()]);
            // Prefer merging straight into MP4/WebM when the source permits it.
            // Avoid a redundant transcode by using yt-dlp's automatic merge for
            // these two common containers, with MKV as a compatible fallback.
            if matches!(format, VideoFormat::Mp4 | VideoFormat::Webm) {
                cmd.args(["--merge-output-format", if format == VideoFormat::Mp4 { "mp4/mkv" } else { "webm/mkv" }]);
            } else { cmd.args(["--merge-output-format", "mkv"]); }
        }
    }
    // Pass Deno explicitly when available, without remote plugin downloads.
    if let Some(deno) = &tools.deno {
        let mut runtime = std::ffi::OsString::from("deno:");
        runtime.push(deno);
        cmd.arg("--js-runtimes").arg(runtime);
    }
    cmd.arg("--").arg(url);
    Ok(cmd)
}

fn parse_line(line: &str) -> Event {
    if let Some(value) = line.strip_prefix("CF_PROGRESS|") {
        let mut p = value.splitn(3, '|');
        let percent = p.next().unwrap_or("").trim();
        let speed = p.next().unwrap_or("").trim();
        let eta = p.next().unwrap_or("").trim();
        let fraction = percent.trim_end_matches('%').trim().parse::<f32>().ok().filter(|x| x.is_finite()).map(|x| (x / 100.0).clamp(0.0, 1.0));
        return Event::Progress { fraction, detail: format!("{percent}  •  {speed}  •  ETA {eta}") };
    }
    if let Some(path) = line.strip_prefix("CF_SAVED|") { return Event::Saved(path.to_owned()); }
    Event::Log(line.to_owned())
}

fn read_output<R: Read + Send + 'static>(reader: R, sender: Sender<Event>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        for line in BufReader::new(reader).split(b'\n') {
            match line {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes);
                    let text = text.trim_end_matches('\r');
                    if !text.is_empty() && sender.send(parse_line(text)).is_err() { break; }
                }
                Err(err) => { let _ = sender.send(Event::Log(format!("Falha lendo saída: {err}"))); break; }
            }
        }
    })
}

fn terminate(child: &mut Child) {
    if !matches!(child.try_wait(), Ok(None)) { return; }
    #[cfg(windows)]
    {
        let mut killer = Command::new("taskkill.exe");
        hidden(&mut killer).args(["/PID", &child.id().to_string(), "/T", "/F"])
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let _ = killer.status();
    }
    #[cfg(target_os="linux")] unsafe { libc::kill(-(child.id() as i32), libc::SIGKILL); }
    let _ = child.kill();
}

pub fn start(req: Request, tools: Tools) -> (mpsc::Receiver<Event>, Arc<AtomicBool>) {
    let (tx, rx) = mpsc::channel();
    let cancelled = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&cancelled);
    thread::spawn(move || {
        let result = run(req, tools, &tx, &flag);
        let _ = tx.send(if flag.load(Ordering::Relaxed) && result.is_err() { Event::Cancelled } else { Event::Finished(result) });
    });
    (rx, cancelled)
}

fn run(req: Request, tools: Tools, tx: &Sender<Event>, cancelled: &AtomicBool) -> Result<(), String> {
    let mut cmd = build_command(&req, &tools)?;
    std::fs::create_dir_all(&req.folder).map_err(|e| format!("Não foi possível criar a pasta: {e}"))?;
    if cancelled.load(Ordering::Relaxed) { return Err("Cancelado".into()); }
    let mut child = cmd.spawn().map_err(|e| format!("Não foi possível iniciar yt-dlp: {e}"))?;
    let stdout = child.stdout.take().expect("stdout configurado como pipe");
    let stderr = child.stderr.take().expect("stderr configurado como pipe");
    let out = read_output(stdout, tx.clone());
    let err = read_output(stderr, tx.clone());
    let result = loop {
        match child.try_wait() {
            Ok(Some(status)) => break if status.success() { Ok(()) } else { Err(format!("yt-dlp terminou com {status}. Consulte o registro abaixo.")) },
            Ok(None) if cancelled.load(Ordering::Relaxed) => {
                terminate(&mut child);
                let _ = child.wait();
                break Err("Cancelado".into());
            }
            Ok(None) => thread::sleep(Duration::from_millis(100)),
            Err(e) => { terminate(&mut child); let _ = child.wait(); break Err(format!("Falha ao monitorar o download: {e}")); }
        }
    };
    // Normally both pipes close when the process and its helpers exit. Limit
    // the wait if an external child unexpectedly retains a pipe handle.
    for _ in 0..40 {
        if out.is_finished() && err.is_finished() { break; }
        thread::sleep(Duration::from_millis(50));
    }
    if out.is_finished() { let _ = out.join(); }
    if err.is_finished() { let _ = err.join(); }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_supported_links() {
        for link in ["https://www.youtube.com/watch?v=abcdefghijk&list=foo", "https://youtu.be/abcdefghijk", "https://youtube.com/shorts/abcdefghijk", "https://x.com/user/status/123", "https://twitter.com/i/web/status/123"] { assert!(validate_url(link).is_ok(), "{link}"); }
    }
    #[test]
    fn refuses_invalid_links_and_injection() {
        for link in ["--help", "https://user@youtube.com/watch?v=abcdefghijk", "file:///C:/Windows/win.ini", "ftp://example.org/movie.mp4", "javascript:alert(1)", "data:text/plain,hello"] { assert!(validate_url(link).is_err(), "{link}"); }
        assert_eq!(identify_url("https://youtube.com.evil.test/watch?v=abcdefghijk").unwrap().1, Platform::Generic);
        assert_eq!(identify_url("http://example.org:8080/movie.mp4?token=123").unwrap().1, Platform::Direct);
        assert_eq!(identify_url("https://example.org/master.m3u8").unwrap().1, Platform::Direct);
        assert_eq!(identify_url("https://example.org/player").unwrap().1, Platform::Generic);
        assert_eq!(identify_url("https://example.org/video.mpd").unwrap().1, Platform::Direct);
    }
    #[test]
    fn parses_progress() {
        match parse_line("CF_PROGRESS| 42.5%|2MiB/s|00:10") { Event::Progress { fraction: Some(f), detail } => { assert!((f - 0.425).abs() < 0.001); assert!(detail.contains("2MiB/s")); }, _ => panic!("progress expected") }
        assert!(matches!(parse_line("CF_PROGRESS|NA|NA|NA"), Event::Progress { fraction: None, .. }));
        assert!(matches!(parse_line("CF_PROGRESS|NaN|NA|NA"), Event::Progress { fraction: None, .. }));
        assert!(matches!(parse_line("CF_SAVED|C:\\videos\\ação.mp4"), Event::Saved(_)));
    }
    #[test]
    fn checks_formats() {
        assert!(Quality::FullHd.sort(VideoFormat::Mp4).starts_with("res:1080,"));
        assert!(Quality::Uhd.sort(VideoFormat::Webm).contains("res:2160"));
        assert_eq!(Output::Audio(AudioFormat::Flac, AudioQuality::K96).profile(), "flac-lossless");
    }
    #[test]
    fn tiktok_links() {
        for link in ["https://www.tiktok.com/@user/video/123456789", "https://vm.tiktok.com/Zabc123/", "https://vt.tiktok.com/Zabc123/", "https://www.tiktok.com/t/Zabc123/"] {
            assert_eq!(identify_url(link).unwrap().1, Platform::TikTok);
        }
        assert_eq!(identify_url("https://tiktok.com.evil.test/@user/video/123").unwrap().1, Platform::Generic);
    }
    #[test]
    fn all_output_profiles_build() {
        let tools = Tools { yt: Some("yt-dlp.exe".into()), ffmpeg: Some("ffmpeg.exe".into()), ffprobe: Some("ffprobe.exe".into()), deno: None };
        let mut req = Request { url: "https://www.tiktok.com/@user/video/123".into(), folder: "Downloads".into(), output: Output::Video(VideoFormat::Mp4, Quality::Best) };
        for format in VideoFormat::ALL { for quality in Quality::ALL {
            req.output = Output::Video(format, quality);
            let cmd = build_command(&req, &tools).unwrap();
            let args: Vec<_> = cmd.get_args().map(|s| s.to_string_lossy().into_owned()).collect();
            assert!(args.windows(2).any(|p| p[0] == "--recode-video" && p[1] == format.ext()));
            assert!(!args.iter().any(|p| p == "--extract-audio"));
        } }
        for format in AudioFormat::ALL { for quality in AudioQuality::ALL {
            req.output = Output::Audio(format, quality);
            let cmd = build_command(&req, &tools).unwrap();
            let args: Vec<_> = cmd.get_args().map(|s| s.to_string_lossy().into_owned()).collect();
            assert!(args.windows(2).any(|p| p[0] == "--audio-format" && p[1] == format.arg()));
            assert_eq!(args.iter().any(|p| p == "--audio-quality"), !format.lossless());
        } }
    }
    #[test]
    fn command_keeps_user_input_as_arguments() {
        let tools = Tools { yt: Some("yt-dlp.exe".into()), ffmpeg: Some("ffmpeg.exe".into()), ffprobe: Some("ffprobe.exe".into()), deno: None };
        let req = Request { url: "https://youtu.be/abcdefghijk?foo=bar&x=y".into(), folder: PathBuf::from("C:\\My Videos & Music"), output: Output::Audio(AudioFormat::Mp3, AudioQuality::K192) };
        let cmd = build_command(&req, &tools).unwrap();
        let args: Vec<_> = cmd.get_args().map(|s| s.to_string_lossy().into_owned()).collect();
        assert!(args.windows(2).any(|p| p[0] == "--paths" && p[1].as_str() == req.folder.to_string_lossy().as_ref()));
        assert!(args.windows(2).any(|p| p[0] == "--audio-format" && p[1] == "mp3"));
        assert_eq!(args[args.len()-2], "--");
        assert_eq!(args.last().unwrap(), &req.url);
        assert!(args.contains(&"--ignore-config".to_owned()));
    }
}
