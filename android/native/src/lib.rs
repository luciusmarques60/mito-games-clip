#[path = "../../../src/source.rs"] mod source;
use jni::{objects::{JObject,JString,JValue,GlobalRef},JavaVM};
use serde::Deserialize;
use slint::{ComponentHandle,ModelRc,VecModel,Image,Timer,TimerMode};
use std::{rc::Rc,time::Duration,cell::RefCell,path::Path};
slint::include_modules!();
struct Bridge { vm:JavaVM, activity:GlobalRef }
impl Bridge {
    fn new(app:&slint::android::AndroidApp)->Result<Self,Box<dyn std::error::Error>> {
        let vm=unsafe{JavaVM::from_raw(app.vm_as_ptr().cast())}?;
        let activity={let env=vm.attach_current_thread()?;let raw=unsafe{JObject::from_raw(app.activity_as_ptr().cast())};env.new_global_ref(&raw)?};
        Ok(Self{vm,activity})
    }
    fn call(&self,cmd:&str,arg:&str)->Result<String,String>{
        let mut env=self.vm.attach_current_thread().map_err(|e|e.to_string())?;
        let result=env.with_local_frame(16,|env|->jni::errors::Result<String>{
            let cmd=env.new_string(cmd)?;let arg=env.new_string(arg)?;
            let out=env.call_method(self.activity.as_obj(),"bridge","(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",&[JValue::Object(cmd.as_ref()),JValue::Object(arg.as_ref())])?.l()?;
            if out.is_null(){return Ok(String::new())} let s=JString::from(out);let text:String=env.get_string(&s)?.into();Ok(text)
        });
        if env.exception_check().unwrap_or(false){let _=env.exception_clear();}
        result.map_err(|e|e.to_string())
    }
}
#[derive(Deserialize)] struct Row{title:String,path:String,preview:String,audio:bool}
#[derive(Deserialize)] struct Snapshot{link:String,status:String,busy:bool,progress:f32,revision:u64,items:Vec<Row>}
fn update(ui:&Mobile,b:&Bridge,last:&mut u64){
    match b.call("snapshot", "").and_then(|v|serde_json::from_str::<Snapshot>(&v).map_err(|e|e.to_string())){
        Ok(s)=>{ui.set_link(s.link.as_str().into());ui.set_source(source::identify_url(&s.link).map(|(_,p)|p.label()).unwrap_or("Cole ou compartilhe um link").into());ui.set_busy(s.busy);ui.set_progress(s.progress.clamp(0.,1.));ui.set_status(s.status.into());if s.revision!=*last{*last=s.revision;ui.set_items(ModelRc::new(VecModel::from(s.items.into_iter().map(|r|Item{title:r.title.into(),path:r.path.into(),audio:r.audio,preview:if r.preview.is_empty(){Image::default()}else{Image::load_from_path(Path::new(&r.preview)).unwrap_or_default()}}).collect::<Vec<_>>())));}},
        Err(e)=>ui.set_status(format!("Erro de comunicação: {e}").into())
    }
}
#[no_mangle] fn android_main(app:slint::android::AndroidApp){
    let bridge=match Bridge::new(&app){Ok(v)=>Rc::new(v),Err(e)=>{eprintln!("JNI: {e}");return}};
    if let Err(e)=slint::android::init(app){eprintln!("Slint: {e}");return}
    let ui=match Mobile::new(){Ok(v)=>v,Err(e)=>{eprintln!("UI: {e}");return}};
    let weak = ui.as_weak();
    let b = bridge.clone();
    ui.on_action(move |cmd, arg| {
        if let Some(ui) = weak.upgrade() {
            let cmd = cmd.as_str();
            let value = if cmd == "start" {
                let url = match source::validate_url(ui.get_link().as_str()) {
                    Ok(url) => url,
                    Err(e) => {
                        ui.set_status(e.into());
                        return;
                    }
                };
                let resolutions = [0, 1080, 720, 480, 360];
                let height = resolutions[ui.get_quality().clamp(0, 4) as usize];
                let audio = ui.get_kind() == 1;
                serde_json::json!({
                    "url": url,
                    "audio": audio,
                    "height": height
                }).to_string()
            } else {
                arg.to_string()
            };
            if let Err(e) = b.call(cmd, &value) {
                ui.set_status(e.into());
            }
        }
    });
    let revision=Rc::new(RefCell::new(u64::MAX));let weak=ui.as_weak();let b=bridge.clone();let timer=Timer::default();timer.start(TimerMode::Repeated,Duration::from_millis(350),move||{if let Some(ui)=weak.upgrade(){update(&ui,&b,&mut revision.borrow_mut());}});
    let _=ui.run();timer.stop();
}
