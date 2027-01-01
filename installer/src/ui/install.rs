use super::{theme,logo,Shared};
use eframe::egui::{self,RichText};
use std::sync::mpsc::{self,Receiver,TryRecvError};
type Reply=Result<String,String>;
fn worker(op:&str,root:&str,game:&str,token:&str)->Reply{
 let path=std::env::current_exe().map_err(|e|e.to_string())?.with_file_name("CNFSetup.exe");
 if crate::hash::file(&path).map_err(|e|format!("Check CNFSetup.exe ({e})"))?!="e155af09de1d086d39d8fea4fe59d7778de1433962f3c8847a2a961ecc6b3d65"{return Err("Extract both programs from the same RC4.3 archive.".into())}
 let mut cmd=std::process::Command::new(path);
 #[cfg(windows)] std::os::windows::process::CommandExt::creation_flags(&mut cmd,0x08000000);
 let out=cmd.args([op,root.trim(),if game.trim().is_empty(){"-"}else{game.trim()},token]).output().map_err(|e|e.to_string())?;
 let text=String::from_utf8_lossy(&out.stdout).trim().to_string();
 if out.status.success(){Ok(text)}else if text.is_empty(){Err(format!("Setup stopped ({})",out.status))}else{Err(text)}
}
#[derive(Default)]
pub struct InstallTab{
 readback:Option<(String,String,Option<String>)>,root:String,game:String,started:bool,state:String,token:String,msg:String,
 job:Option<Receiver<Reply>>,action:&'static str,confirm:&'static str,
}
fn field(ui:&mut egui::Ui,title:&str,hint:&str,path:&mut String){
 theme::title(ui,title,None);
 ui.horizontal(|ui|{
 ui.add(egui::TextEdit::singleline(path).desired_width(ui.available_width()-116.).hint_text(hint).margin(egui::vec2(8.,6.)));
 if ui.button("Browse…").clicked(){if let Some(p)=rfd::FileDialog::new().pick_folder(){*path=p.display().to_string()}}
 });ui.add_space(10.);
}
impl InstallTab{
 pub fn new()->Self{Self::default()}
 pub fn busy(&self)->bool{self.job.is_some()}
 fn start(&mut self,op:&'static str,ctx:egui::Context){
 let (tx,rx)=mpsc::channel();self.job=Some(rx);self.action=op;self.confirm="";self.msg.clear();self.state.clear();
 let (root,game,t)=(self.root.clone(),self.game.clone(),std::mem::take(&mut self.token));
 std::thread::spawn(move||{
 let res=worker(op,&root,&game,if op=="check"{"-"}else{&t});
 let _=tx.send(res);ctx.request_repaint();
 });
 }
 fn poll(&mut self,shared:&mut Shared,ctx:egui::Context){
 let Some(rx)=&self.job else{return};
 let reply=match rx.try_recv(){Err(TryRecvError::Empty)=>{ctx.request_repaint_after(std::time::Duration::from_millis(200));return},Err(_)=>Err("Setup interrupted. Check files again.".into()),Ok(r)=>r};
 self.job=None;
 match reply{
 Err(e)=>self.msg=e,
 Ok(s) if self.action=="check"=>{
 let parts:Vec<_>=s.lines().collect();
 if let [state,root,game,token]=parts.as_slice(){
 self.state=state.to_string();self.root=root.to_string();self.game=game.to_string();self.token=token.to_string();
 if matches!(self.state.as_str(),"installed"|"update"|"recoverable"){
 shared.settings.cnf_root=self.root.clone();shared.register_game_folder(&self.game);
 }
 }else{self.msg="Setup returned an incomplete result. Check files again.".into()}
 }
 Ok(_) if self.action=="restore"=>{
 shared.settings.game_folder.clear();shared.refresh_registered_game();shared.toast("Original files restored. Edited bindings were archived.",true);
 }
 Ok(_)=>{shared.toast("CNF files updated. Checking installation…",true);self.start("check",ctx)}
 }
 }
 pub fn ui(&mut self,ui:&mut egui::Ui,shared:&mut Shared,dirty:bool){
 if !self.started{self.started=true;self.root=shared.settings.cnf_root.clone();self.game=shared.settings.game_folder.clone()}
 self.poll(shared,ui.ctx().clone());
 let lock=dirty||shared.busy()||shared.pending().is_some();
 super::page(ui,720.,|ui|{
 logo::show(ui,logo::Kind::Install);
 ui.label(RichText::new("CNF   /   Installation").size(22.).strong());
 ui.label(theme::muted("Close CNF and the game before changing files. Keep your existing AVRT add-on in place."));
 ui.add_space(12.);
 theme::card().show(ui,|ui|{
 ui.set_width(ui.available_width());
 let before=(self.root.clone(),self.game.clone());
 ui.add_enabled_ui(!self.busy(),|ui|{
 if let Some(p)=ui.ctx().input(|i|i.raw.dropped_files.first().and_then(|f|f.path.clone())){self.root=p.display().to_string()}
 field(ui,"CNF folder","Choose the folder containing launch.cmd or drop launch.cmd here",&mut self.root);
 field(ui,"Game folder","Leave empty for automatic detection",&mut self.game);
 });
 if before!=(self.root.clone(),self.game.clone()){self.state.clear();self.confirm="";self.msg.clear();self.token.clear()}
 if lock{ui.colored_label(theme::WARN,"Finish or discard pending binding changes before managing files.");}
 if ui.add_enabled(!lock&&!self.busy()&&!self.root.trim().is_empty(),theme::primary("Check files")).clicked(){self.start("check",ui.ctx().clone())}
 });
 ui.add_space(10.);
 if self.busy(){ui.horizontal(|ui|{ui.spinner();ui.label("Working… Keep this window open.");});return}
 if !self.msg.is_empty(){ui.colored_label(theme::BAD,&self.msg);return}
 let (label,note,op)=match self.state.as_str(){
 "ready"=>("Ready to install","Back up game files and AVRT, install the shared loader and Baseline 1.0 bindings, and disable VISE keyboard input.","install"),
 "recoverable"=>("CNF RC4.3 installed","Open Pause → Key Bindings in game. A verified rollback is available if needed.","recover"),
 "update"=>("Earlier CNF runtime detected","Back up the starter and INI, then install the customized 0.7.1 CNF runtime. Keep your bindings, shared loader and AVRT add-on.","update"),
 "installed"=>("CNF RC4.3 installed","Open Pause → Key Bindings in game. Use the Bindings tab here for advanced edits.",""),
 "incomplete"=>("Incomplete installation","Restore the saved files before reinstalling.",""),
 _=>return};
 theme::card().show(ui,|ui|{
 ui.set_width(ui.available_width());
 theme::pill(ui,label,if self.state=="incomplete"{theme::WARN}else{theme::GOOD});
 ui.label(note);ui.add_space(10.);
 if matches!(self.state.as_str(),"installed"|"recoverable"|"update"){
 ui.label(theme::muted(format!("Bindings file   {}\\truekeys.ini",self.game)));
 if let Some(text)=crate::app::files::read_text(&std::path::Path::new(&self.game).join("truekeys.ini")){
 if !self.readback.as_ref().is_some_and(|r|r.0==text){
 let (cfg,notes)=crate::runtime_config::Config::parse(&text);
 let key=cfg.pressure_key.map(crate::runtime_config::key_name).unwrap_or("Off".into());
 self.readback=Some((text,format!("Saved on disk    •    Pressure meter   {key}    •    Mouse look   {}",cfg.mouse.camera.name()),notes.into_iter().next()));
 }
 if let Some((_,summary,note))=&self.readback{ui.label(summary);
 if let Some(line)=note{ui.colored_label(theme::WARN,line);}}
 }
 }
 ui.add_enabled_ui(!lock,|ui|{
 if self.confirm.is_empty(){
 ui.horizontal(|ui|{
 if op!=""&&ui.add(theme::primary(if op=="install"{"Install"}else if op=="update"{"Update to RC4.3"}else{"Roll back CNF update"})).clicked(){self.confirm=op}
 if self.state!="ready"&&ui.add(theme::danger("Restore original files")).clicked(){self.confirm="restore"}
 });
 }else{
 let restore=self.confirm=="restore";
 if self.confirm=="recover"{ui.colored_label(theme::WARN,"Restore the previous CNF starter and runtime. Keep your current bindings.");}
 if restore{ui.colored_label(theme::WARN,"Remove TrueKeys and restore the pre-install files, including AVRT. Your current INI will be archived.");}
 ui.horizontal(|ui|{
 if ui.add(if restore{theme::danger("Confirm restore")}else{theme::primary("Confirm changes")}).clicked(){self.start(self.confirm,ui.ctx().clone())}
 if ui.button("Cancel").clicked(){self.confirm=""}
 });
 }
 });
 });
 });
 }
}
