#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod source; mod download; mod tools; mod media; mod settings;
use chrono::Timelike;
use download::{AudioFormat, AudioQuality, Event, Output, Quality, Request, VideoFormat};
use slint::{ComponentHandle, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode, VecModel};
use std::{cell::RefCell, collections::{HashMap, VecDeque}, path::{Path,PathBuf}, process::{Child,Command,Stdio}, rc::Rc, sync::{atomic::{AtomicBool, Ordering}, mpsc::Receiver, Arc}, time::{Duration,Instant}};
slint::include_modules!();
const PAGE: usize = 8;
const COLORS: [(u8,u8,u8);6] = [(255,146,47),(80,209,206),(186,156,255),(241,108,131),(148,212,109),(101,166,255)];
struct State {
    tools: tools::Tools, files: VecDeque<String>, settings: settings::Settings,
    page: usize, visible: Vec<String>, images: HashMap<String,Image>,
    render: Option<Receiver<media::RenderResult>>, render_file: Option<String>,
    download: Option<(Receiver<Event>,Arc<AtomicBool>)>, player: Option<media::Player>,
    full: Option<Child>, dependency: Option<Child>, log: VecDeque<String>, saved_count: usize,
    last_theme: Instant,
}
fn title(path:&str)->String {Path::new(path).file_name().map(|s|s.to_string_lossy().into_owned()).unwrap_or_else(||path.into())}
fn status(ui:&Studio,s:impl Into<slint::SharedString>){ui.set_status(s.into());}
fn beep(enabled:bool) { if enabled { #[cfg(windows)] { #[link(name="user32")] extern "system" {fn MessageBeep(kind:u32)->i32;} unsafe {MessageBeep(0x40);} } } }
fn theme(ui:&Studio) {
    let hour=chrono::Local::now().hour(); let dark=match ui.get_theme_mode(){1=>true,2=>false,_=>hour>=18||hour<6};
    if ui.get_dark()!=dark {ui.set_dark(dark);}
    let (r,g,b)=COLORS[ui.get_accent_index().clamp(0,5) as usize];
    ui.set_accent(slint::Color::from_rgb_u8(r,g,b));
}
fn detect(ui:&Studio,s:&mut State){s.tools=tools::Tools::detect(); ui.set_ready(s.tools.ready()); let entries=[("yt-dlp",s.tools.yt.is_some()),("FFmpeg",s.tools.ffmpeg.is_some()),("FFprobe",s.tools.ffprobe.is_some()),("FFplay",tools::find("ffplay").is_some()),("Deno",s.tools.deno.is_some())]; ui.set_tools_status(entries.into_iter().map(|(n,ok)|format!("{} {}",if ok{"✓"}else{"○"},n)).collect::<Vec<_>>().join("  •  ").into());}
fn save_library(ui:&Studio,s:&State){if let Err(e)=media::save(&s.files){status(ui,format!("Erro ao salvar biblioteca: {e}"));}}
fn add_file(s:&mut State,path:&str) -> bool {
    let Ok(p)=std::fs::canonicalize(path) else {return false}; if !p.is_file(){return false}
    // Preserve ordinary Win32 paths, without the extended prefix when it is safe.
    let p=p.to_string_lossy().into_owned();
    #[cfg(windows)] let p=if let Some(rest)=p.strip_prefix(r"\\?\UNC\"){format!(r"\\{rest}")}else{p.strip_prefix(r"\\?\").unwrap_or(&p).to_string()};
    s.files.retain(|v|v!=&p); s.files.push_front(p); s.files.truncate(media::LIMIT); true
}
fn rebuild(ui:&Studio,s:&mut State){
    let q=ui.get_query().to_lowercase(); let matched=s.files.iter().filter(|p|title(p).to_lowercase().contains(&q)).cloned().collect::<Vec<_>>();
    let pages=matched.len().div_ceil(PAGE).max(1); s.page=s.page.min(pages-1);
    let visible=matched.into_iter().skip(s.page*PAGE).take(PAGE).collect::<Vec<_>>();
    s.images.retain(|p,_|visible.contains(p)); s.visible=visible;
    let rows=s.visible.iter().map(|p|{let path=Path::new(p); let detail=match path.metadata(){Ok(m)=>format!("{}  •  {:.1} MB",path.extension().unwrap_or_default().to_string_lossy().to_uppercase(),m.len() as f64/1_000_000.0),Err(_)=>"Arquivo indisponível".into()};MediaRow{path:p.as_str().into(),title:title(p).into(),detail:detail.into(),audio:media::is_audio(path),preview:s.images.get(p).cloned().unwrap_or_default()}}).collect::<Vec<_>>();
    ui.set_media(ModelRc::new(VecModel::from(rows))); ui.set_library_info(format!("{} arquivos • Página {} de {}",s.files.len(),s.page+1,pages).into());
}
fn stop_player(ui:&Studio,s:&mut State){s.player=None;if let Some(mut child)=s.full.take(){let _=child.kill();let _=child.wait();}ui.set_playing("".into());ui.set_player_progress(0.0);}
fn play_full(file:&str,volume:i32)->Result<Child,String>{let path=std::path::absolute(file).map_err(|e|e.to_string())?;if !path.is_file(){return Err("Arquivo não encontrado".into())}let exe=tools::find("ffplay").ok_or("Instale FFplay nas preferências")?;let mut cmd=Command::new(exe);tools::hidden(&mut cmd).args(["-hide_banner","-loglevel","error","-fs","-autoexit","-protocol_whitelist","file,pipe","-volume"]).arg(volume.to_string());if media::is_audio(&path){cmd.args(["-showmode","1"]);}cmd.arg("-i").arg(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e|e.to_string())}
#[cfg(windows)]
fn dep_command(update:bool)->Result<Child,String>{
    let dir=std::env::current_exe().map_err(|e|e.to_string())?.parent().ok_or("Pasta indisponível")?.to_path_buf();
    let script=dir.join("Componentes.ps1"); if !script.is_file(){return Err("Componentes.ps1 ausente. Recompile ou reinstale o Mito Games Clip.".into())}
    let mut cmd=Command::new("powershell.exe");cmd.args(["-NoProfile","-ExecutionPolicy","Bypass","-File"]).arg(script); if update {cmd.arg("-Update");} #[cfg(windows)] {use std::os::windows::process::CommandExt; cmd.creation_flags(0x10);} cmd.spawn().map_err(|e|e.to_string())
}
#[cfg(target_os="linux")]
fn dep_command(update:bool)->Result<Child,String>{
    let script=tools::component_script().ok_or("Execute linux/Componentes.sh no terminal para instalar os componentes.")?;
    let terminal=tools::find("x-terminal-emulator").or_else(||tools::find("xterm")).ok_or("Abra um terminal e execute Componentes.sh --install (ou --update).")?;
    let mut cmd=Command::new(terminal); cmd.arg("-e").arg("bash").arg(script).arg(if update{"--update"}else{"--install"}); cmd.spawn().map_err(|e|e.to_string())
}

fn action(ui:&Studio,s:&mut State,action:&str,arg:&str){
    match action {
        "downloads"=>ui.set_page(0),"library"=>{ui.set_page(1);rebuild(ui,s);beep(ui.get_sounds());},"settings"=>ui.set_page(2),
        "identify"=>ui.set_source_label(download::identify_url(ui.get_link().as_str()).map(|(_,p)|p.label().into()).unwrap_or_else(|_|"Cole um link HTTP ou HTTPS".into())),
        "folder"=>{if let Some(p)=rfd::FileDialog::new().set_directory(ui.get_folder().as_str()).pick_folder(){ui.set_folder(p.to_string_lossy().as_ref().into());}},
        "start"=>{
            if s.download.is_some(){return} if s.dependency.is_some(){status(ui,"Aguarde a instalação dos componentes terminar.");return} detect(ui,s);
            if !s.tools.ready(){status(ui,"Instale os componentes nas preferências.");ui.set_page(2);return}
            let url=match download::validate_url(ui.get_link().as_str()){Ok(u)=>u,Err(e)=>{status(ui,e);return}};
            let folder=ui.get_folder();if folder.trim().is_empty(){status(ui,"Selecione a pasta de destino.");return}
            let output=if ui.get_kind()==0{Output::Video(VideoFormat::ALL[ui.get_video_format().clamp(0,5) as usize],Quality::ALL[ui.get_video_quality().clamp(0,7) as usize])}else{Output::Audio(AudioFormat::ALL[ui.get_audio_format().clamp(0,7) as usize],AudioQuality::ALL[ui.get_audio_quality().clamp(0,4) as usize])};
            s.download=Some(download::start(Request{url,folder:PathBuf::from(folder.as_str()),output},s.tools.clone()));s.saved_count=0;s.log.clear();ui.set_diagnostics("".into());ui.set_progress(0.0);ui.set_busy(true);ui.set_page(0);status(ui,"Iniciando download...");ui.set_detail("Consultando fonte de mídia".into());
        },
        "cancel"=>{if let Some((_,flag))=&s.download{flag.store(true,Ordering::Relaxed);status(ui,"Cancelando...");}},
        "search"=>{s.page=0;rebuild(ui,s);},"prev"=>{s.page=s.page.saturating_sub(1);rebuild(ui,s);},"next"=>{s.page+=1;rebuild(ui,s);},
        "import"=>{if let Some(paths)=rfd::FileDialog::new().add_filter("Mídias",&["mp4","mkv","mov","webm","avi","flv","mp3","m4a","wav","flac","aac","ogg","opus","alac"]).pick_files(){for p in paths{add_file(s,p.to_string_lossy().as_ref());}s.page=0;save_library(ui,s);ui.set_page(1);rebuild(ui,s);}},
        "preview"=>{stop_player(ui,s);match media::Player::start(arg,ui.get_volume().clamp(0,100) as u32){Ok(p)=>{s.player=Some(p);ui.set_playing(format!("Prévia • {}",title(arg)).into());},Err(e)=>status(ui,e)}},
        "fullscreen"=>{stop_player(ui,s);match play_full(arg,ui.get_volume().clamp(0,100)){Ok(p)=>{s.full=Some(p);ui.set_playing(format!("Tela cheia • {}",title(arg)).into());},Err(e)=>status(ui,e)}},
        "stop"=>stop_player(ui,s),"open"=>{if let Err(e)=tools::open_media(Path::new(arg)){status(ui,e.to_string());}},
        "reveal"=>{if let Some(p)=Path::new(arg).parent(){if let Err(e)=tools::open_folder(p){status(ui,e.to_string());}}},
        "remove"=>{s.files.retain(|p|p!=arg);save_library(ui,s);rebuild(ui,s);},
        "theme"=>theme(ui),
        "save-settings"=>{
            let keys=[ui.get_key_download(),ui.get_key_library(),ui.get_key_import(),ui.get_key_stop()].map(|k|k.trim().to_ascii_lowercase());
            if !settings::validate_keys(&keys){status(ui,"Use quatro letras distintas (A–Z), sem A/C/V/X/Z/Y reservadas à edição.");return}
            s.settings.theme=ui.get_theme_mode();s.settings.accent=ui.get_accent_index();s.settings.motion=ui.get_motion_level();s.settings.volume=ui.get_volume();s.settings.sounds=ui.get_sounds();s.settings.keys=keys;theme(ui);
            match s.settings.save(){Ok(())=>status(ui,"Preferências salvas."),Err(e)=>status(ui,e)}
        },
        "welcome"=>{ui.set_welcome_progress(0.0);ui.set_welcome(true);},
        "dismiss"=>{ui.set_welcome(false);s.settings.welcomed=true;if let Err(e)=s.settings.save(){status(ui,e);}},
        "detect"=>{detect(ui,s);s.images.clear();rebuild(ui,s);status(ui,"Detecção concluída.");},
        "install-tools"|"update-tools"=>{if s.download.is_some(){status(ui,"Finalize o download antes de alterar os componentes.");return}if s.dependency.is_some(){status(ui,"Já existe uma instalação em andamento.");return}match dep_command(action=="update-tools"){Ok(c)=>{s.dependency=Some(c);status(ui,"Acompanhe a instalação na janela do terminal.");},Err(e)=>status(ui,e)}},
        _=>{}
    }
}
fn tick(ui:&Studio,s:&mut State){
    if ui.get_welcome() && ui.get_welcome_progress()<1.0 {ui.set_welcome_progress(1.0);}
    if s.last_theme.elapsed()>Duration::from_secs(30){theme(ui);s.last_theme=Instant::now();}
    let mut done=false;let mut new_file=false;
    if let Some((rx,_))=&s.download {
        let events:Vec<_>=rx.try_iter().take(120).collect();
        for e in events {match e {
            Event::Progress{fraction,detail}=>{if let Some(v)=fraction{ui.set_progress(v);}status(ui,"Baixando / processando mídia");ui.set_detail(detail.into());},
            Event::Log(line)=>{s.log.push_back(line.chars().take(450).collect());while s.log.len()>4{s.log.pop_front();}ui.set_diagnostics(s.log.iter().cloned().collect::<Vec<_>>().join("\n").into());},
            Event::Saved(path)=>{if add_file(s,&path){s.saved_count+=1;new_file=true;}},
            Event::Finished(result)=>{done=true;match result{Ok(())=>{ui.set_progress(1.0);status(ui,if s.saved_count>0{"Download concluído"}else{"Motor finalizado; nenhum arquivo foi identificado"});beep(ui.get_sounds());},Err(e)=>status(ui,e)}},
            Event::Cancelled=>{done=true;status(ui,"Download cancelado");}
        }}
    }
    if done {s.download=None;ui.set_busy(false);ui.set_detail("Sem atividade em andamento".into());}
    if new_file {s.page=0;save_library(ui,s);rebuild(ui,s);}
    if let Some(rx)=&s.render {match rx.try_recv(){Ok((p,res))=>{s.render=None;s.render_file=None;if s.visible.contains(&p){let image=res.map(|bytes|Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&bytes,media::WIDTH as u32,media::HEIGHT as u32))).unwrap_or_default();s.images.insert(p,image);rebuild(ui,s);}},Err(std::sync::mpsc::TryRecvError::Disconnected)=>{if let Some(p)=s.render_file.take(){s.images.insert(p,Image::default());}s.render=None;},_=>{}}}
    if ui.get_page()==1&&s.render.is_none(){if let Some(ff)=&s.tools.ffmpeg {if let Some(p)=s.visible.iter().find(|p|!s.images.contains_key(*p)){s.render_file=Some(p.clone());s.render=Some(media::start_render(ff.clone(),p.clone()));}}}
    if let Some(p)=s.player.as_mut(){ui.set_player_progress(p.fraction());match p.poll(){Ok(false)=>{},Ok(true)=>stop_player(ui,s),Err(e)=>{stop_player(ui,s);status(ui,e);}}}
    if let Some(p)=s.full.as_mut(){match p.try_wait(){Ok(None)=>{},Ok(Some(code))=>{s.full=None;ui.set_playing("".into());if !code.success(){status(ui,format!("FFplay encerrou com {code}"));}},Err(e)=>{stop_player(ui,s);status(ui,e.to_string());}}}
    if let Some(p)=s.dependency.as_mut(){match p.try_wait(){Ok(None)=>{},Ok(Some(code))=>{s.dependency=None;detect(ui,s);s.images.clear();rebuild(ui,s);status(ui,if code.success(){"Componentes verificados. Consulte o diagnóstico."}else{"Instalação não concluída. Consulte a saída do terminal."});},Err(e)=>{s.dependency=None;status(ui,e.to_string());}}}
}
fn main()->Result<(),slint::PlatformError>{
    let ui=Studio::new()?; let settings=settings::Settings::load(); let loaded=media::load();let (files,error)=match loaded{Ok(v)=>(v,None),Err(e)=>(VecDeque::new(),Some(e))};
    ui.set_theme_mode(settings.theme);ui.set_accent_index(settings.accent);ui.set_motion_level(settings.motion);ui.set_volume(settings.volume);ui.set_sounds(settings.sounds);ui.set_welcome(!settings.welcomed);ui.set_key_download(settings.keys[0].as_str().into());ui.set_key_library(settings.keys[1].as_str().into());ui.set_key_import(settings.keys[2].as_str().into());ui.set_key_stop(settings.keys[3].as_str().into());ui.set_folder(tools::default_folder().to_string_lossy().as_ref().into());theme(&ui);
    let state=Rc::new(RefCell::new(State{tools:tools::Tools::default(),files,settings,page:0,visible:vec![],images:HashMap::new(),render:None,render_file:None,download:None,player:None,full:None,dependency:None,log:VecDeque::new(),saved_count:0,last_theme:Instant::now()}));
    {let mut s=state.borrow_mut();detect(&ui,&mut s);rebuild(&ui,&mut s);if let Some(e)=error{status(&ui,e);}}
    let weak=ui.as_weak();let st=state.clone();ui.on_action(move |a,p|{if let Some(ui)=weak.upgrade(){if let Ok(mut s)=st.try_borrow_mut(){action(&ui,&mut s,a.as_str(),p.as_str());}}});
    let weak=ui.as_weak();let st=state.clone();ui.on_shortcut(move |key,ctrl|{if !ctrl{return false}let Some(ui)=weak.upgrade() else{return false};if ui.get_welcome(){return false}let mut key=key.to_ascii_lowercase();if key.len()==1 && (1..=26).contains(&key.as_bytes()[0]) {key=((key.as_bytes()[0]+96) as char).to_string();}let Ok(mut s)=st.try_borrow_mut() else{return false};let Some(i)=s.settings.keys.iter().position(|k|k==&key)else{return false};action(&ui,&mut s,["start","library","import","stop"][i],"");true});
    let timer=Timer::default();let weak=ui.as_weak();let st=state.clone();timer.start(TimerMode::Repeated,Duration::from_millis(150),move||{if let Some(ui)=weak.upgrade(){if let Ok(mut s)=st.try_borrow_mut(){tick(&ui,&mut s);}}});
    // Never leave active downloads or players behind after closing the window.
    let st=state.clone();ui.window().on_close_requested(move||{if st.borrow().download.is_some(){if let Some((_,flag))=&st.borrow().download{flag.store(true,Ordering::Relaxed);}slint::CloseRequestResponse::KeepWindowShown}else{slint::CloseRequestResponse::HideWindow}});
    let result=ui.run();timer.stop();let mut s=state.borrow_mut();stop_player(&ui,&mut s);result
}
