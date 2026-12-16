use url::Url;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform { Youtube, X, TikTok, Instagram, Vimeo, Twitch, Reddit, Facebook, Dailymotion, Direct, Generic }
impl Platform {
    pub fn label(self) -> &'static str { match self { Self::Youtube => "YouTube", Self::X => "X / Twitter", Self::TikTok => "TikTok", Self::Instagram => "Instagram", Self::Vimeo => "Vimeo", Self::Twitch => "Twitch", Self::Reddit => "Reddit", Self::Facebook => "Facebook", Self::Dailymotion => "Dailymotion", Self::Direct => "Link direto / stream", Self::Generic => "Web · extração automática" } }
}

pub fn identify_url(raw: &str) -> Result<(String, Platform), String> {
    let url = Url::parse(raw.trim()).map_err(|_| "Cole uma URL HTTP ou HTTPS válida.".to_owned())?;
    if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty() || url.password().is_some() || url.host_str().is_none() {
        return Err("Use HTTP ou HTTPS, sem credenciais na URL.".into());
    }
    let host = url.host_str().unwrap_or_default();
    let domain = |name: &str| host == name || host.strip_suffix(name).is_some_and(|prefix| prefix.ends_with('.'));
    let ext = url.path().rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let platform = if ["mp4", "mkv", "webm", "mov", "avi", "flv", "m3u8", "mpd", "mp3", "m4a", "aac", "wav", "flac", "ogg", "opus", "m4v", "ts"].contains(&ext.as_str()) { Platform::Direct }
        else if domain("youtube.com") || domain("youtu.be") { Platform::Youtube }
        else if domain("x.com") || domain("twitter.com") { Platform::X }
        else if domain("tiktok.com") { Platform::TikTok }
        else if domain("instagram.com") { Platform::Instagram }
        else if domain("vimeo.com") { Platform::Vimeo }
        else if domain("twitch.tv") { Platform::Twitch }
        else if domain("reddit.com") || domain("redd.it") { Platform::Reddit }
        else if domain("facebook.com") || domain("fb.watch") { Platform::Facebook }
        else if domain("dailymotion.com") || domain("dai.ly") { Platform::Dailymotion }
        else { Platform::Generic };
    Ok((url.to_string(), platform))
}
pub fn validate_url(raw: &str) -> Result<String, String> { identify_url(raw).map(|(url, _)| url) }

