mod engine;mod platform;mod particle_assets;mod explosion;
use eframe::egui::{self,Color32,TextureHandle,TextureOptions};
use engine::{Project,Engine,Layer,Kind,Sprite,PRESETS,BLAST_PRESETS,SCHEMES,ZONES};
use std::sync::{Arc,atomic::{AtomicBool,AtomicUsize,Ordering},mpsc};
use std::time::{Duration,Instant};
#[derive(Clone,serde::Serialize,serde::Deserialize)]struct UserPreset{name:String,kind:Kind,params:engine::Params,targets:[bool;9]}
struct ExportJob{cancel:Arc<AtomicBool>,progress:Arc<AtomicUsize>,rx:mpsc::Receiver<engine::Result<Vec<u8>>>,name:String,mime:String}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Page { Scene, Layers, Settings, Export }
const AMBER:Color32=Color32::from_rgb(255,185,88);
fn card(ui:&mut egui::Ui,selected:bool,add:impl FnOnce(&mut egui::Ui)){let dark=ui.visuals().dark_mode;let fill=if dark{Color32::from_rgb(35,38,44)}else{Color32::from_rgb(250,250,252)};let stroke=if selected{if dark{AMBER}else{Color32::from_rgb(165,100,24)}}else{ui.visuals().widgets.noninteractive.bg_stroke.color};egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.,stroke)).corner_radius(10).inner_margin(10).show(ui,add);}
fn apply_theme(ctx:&egui::Context,dark:bool){let mut v=if dark{egui::Visuals::dark()}else{egui::Visuals::light()};if dark{v.panel_fill=Color32::from_rgb(24,26,31);v.window_fill=Color32::from_rgb(31,34,40);v.extreme_bg_color=Color32::from_rgb(17,19,23);v.faint_bg_color=Color32::from_rgb(35,38,44);v.widgets.inactive.bg_fill=Color32::from_rgb(45,49,56);v.widgets.hovered.bg_fill=Color32::from_rgb(60,64,71);v.widgets.active.bg_fill=Color32::from_rgb(74,67,53);v.override_text_color=Some(Color32::from_rgb(235,238,244));v.widgets.inactive.fg_stroke=egui::Stroke::new(1.,Color32::from_rgb(218,224,234));v.widgets.hovered.fg_stroke=egui::Stroke::new(1.,Color32::WHITE);v.widgets.noninteractive.fg_stroke=egui::Stroke::new(1.,Color32::from_rgb(192,202,215));v.widgets.noninteractive.bg_stroke=egui::Stroke::new(1.,Color32::from_rgb(57,61,69));v.selection.bg_fill=Color32::from_rgb(102,74,40);v.selection.stroke=egui::Stroke::new(1.,AMBER);}else{v.panel_fill=Color32::from_rgb(242,243,246);v.window_fill=Color32::WHITE;v.selection.bg_fill=Color32::from_rgb(242,216,180);v.selection.stroke=egui::Stroke::new(1.,Color32::from_rgb(150,90,20));}ctx.set_visuals(v);let mut style=(*ctx.style()).clone();style.spacing.item_spacing=egui::vec2(6.,6.);style.spacing.interact_size.y=if cfg!(target_os="android"){34.}else{30.};style.spacing.button_padding=egui::vec2(9.,4.);style.spacing.slider_width=150.;style.text_styles.insert(egui::TextStyle::Body,egui::FontId::proportional(14.));style.text_styles.insert(egui::TextStyle::Button,egui::FontId::proportional(14.));style.text_styles.insert(egui::TextStyle::Heading,egui::FontId::proportional(21.));ctx.set_style(style);}

#[derive(Clone,Copy,Default)]
struct SliderGesture { start:Option<egui::Pos2>, value:f64, width:f32, mode:u8 }
impl SliderGesture {
 fn direction(dx:f32,dy:f32)->u8{
  // Lock the gesture once. Vertical gestures never become slider drags.
  if dy.abs()>=9.&&dy.abs()>=dx.abs()*0.8{2}
  else if dx.abs()>=12.&&dx.abs()>dy.abs()*1.5{1}
  else{0}
 }
 fn advance(&mut self,pos:egui::Pos2)->Option<f64>{
  let start=self.start?;let dx=pos.x-start.x;let dy=pos.y-start.y;
  if self.mode==0{self.mode=Self::direction(dx,dy);}
  if self.mode==1{Some(dx as f64/self.width.max(1.) as f64)}else{None}
 }
}
// On Android the track is hover-only: ScrollArea receives vertical drags.
// We read pointer movement ourselves, without claiming a click or changing a
// number on touch-down. The desktop keeps its native egui slider behavior.
fn safe_slider<T:egui::emath::Numeric>(ui:&mut egui::Ui,id:impl std::hash::Hash,value:&mut T,range:std::ops::RangeInclusive<T>,controls:bool)->bool{
 if !cfg!(target_os="android"){return ui.add(egui::Slider::new(value,range).show_value(controls)).changed()}
 let lo=range.start().to_f64();let hi=range.end().to_f64();
 let span=(hi-lo).max(f64::EPSILON);let before=value.to_f64();
 let id=ui.make_persistent_id(id);
 let mut g=ui.ctx().data_mut(|d|d.get_temp::<SliderGesture>(id).unwrap_or_default());
 let (rect,_)=ui.allocate_exact_size(egui::vec2(ui.available_width().max(40.),34.),egui::Sense::hover());
 let track=egui::Rect::from_min_max(egui::pos2(rect.left()+12.,rect.center().y-3.),egui::pos2((rect.right()-12.).max(rect.left()+13.),rect.center().y+3.));
 let (pressed,down,pos)=ui.input(|i|(i.pointer.primary_pressed(),i.pointer.primary_down(),i.pointer.interact_pos()));
 if pressed{
  g=SliderGesture::default();
  if let Some(pos)=pos{if rect.contains(pos)&&ui.clip_rect().contains(pos){g=SliderGesture{start:Some(pos),value:before,width:track.width(),mode:0};}}
 }
 if down{if let Some(pos)=pos{if let Some(delta)=g.advance(pos){*value=T::from_f64((g.value+delta*span).clamp(lo,hi));}}}else{g=SliderGesture::default();}
 ui.ctx().data_mut(|d|d.insert_temp(id,g));
 let f=((value.to_f64()-lo)/span).clamp(0.,1.) as f32;
 let knob=egui::pos2(track.left()+track.width()*f,track.center().y);
 let painter=ui.painter();
 painter.rect_filled(track,3.,ui.visuals().widgets.inactive.bg_fill);
 painter.rect_filled(egui::Rect::from_min_max(track.min,egui::pos2(knob.x,track.max.y)),3.,AMBER);
 painter.circle_filled(knob,8.,AMBER);
 if controls{ui.horizontal(|ui|{
  let mut step=span/100.;
  if T::INTEGRAL{step=step.round().max(1.);}
  if ui.button("−").clicked(){*value=T::from_f64((value.to_f64()-step).clamp(lo,hi));}
  let label=if T::INTEGRAL{format!("{:.0}",value.to_f64())}else{format!("{:.2}",value.to_f64())};
  ui.label(egui::RichText::new(label).monospace());
  if ui.button("+").clicked(){*value=T::from_f64((value.to_f64()+step).clamp(lo,hi));}
 });}
 value.to_f64()!=before
}
#[cfg(test)]mod slider_tests{
 use super::*;
 #[test]fn tap_and_vertical_scroll_never_change_value(){
  let mut g=SliderGesture{start:Some(egui::pos2(0.,0.)),value:50.,width:100.,mode:0};
  assert_eq!(g.advance(egui::pos2(2.,2.)),None);
  assert_eq!(g.advance(egui::pos2(4.,15.)),None);
  assert_eq!(g.mode,2);
  assert_eq!(g.advance(egui::pos2(80.,16.)),None);
 }
 #[test]fn horizontal_drag_locks_only_after_threshold(){
  let mut g=SliderGesture{start:Some(egui::pos2(0.,0.)),value:50.,width:100.,mode:0};
  assert_eq!(g.advance(egui::pos2(5.,1.)),None);
  assert_eq!(g.advance(egui::pos2(20.,2.)),Some(0.2));
  assert_eq!(g.advance(egui::pos2(30.,25.)),Some(0.3));
 }
}

pub struct Editor{page:Page,dark:bool,zoom:f32,checker:bool,project:Project,engine:Option<Engine>,preview:image::RgbaImage,scratch:image::RgbaImage,rebuild_at:Instant,rendered_at:Instant,preview_fps:u32,texture:Option<TextureHandle>,selected:usize,time:f32,playing:bool,last:Instant,dirty:bool,rebuild:bool,new_kind:Kind,status:String,preset_name:String,presets:Vec<UserPreset>,job:Option<ExportJob>,zone:usize,brush:u32,mask_texture:Option<TextureHandle>,mask_dirty:bool}
impl Editor{
 pub fn new(cc:&eframe::CreationContext<'_>)->Self{#[cfg(target_os="android")]platform::set_repaint(cc.egui_ctx.clone());apply_theme(&cc.egui_ctx,true);Self{page:Page::Scene,dark:true,zoom:1.,checker:true,project:Project::demo(),engine:None,preview:image::RgbaImage::new(0,0),scratch:image::RgbaImage::new(0,0),rebuild_at:Instant::now(),rendered_at:Instant::now(),preview_fps:30,texture:None,selected:0,time:0.,playing:false,last:Instant::now(),dirty:true,rebuild:true,new_kind:Kind::Destroy,status:"Готово".into(),preset_name:String::new(),presets:Vec::new(),job:None,zone:1,brush:3,mask_texture:None,mask_dirty:true}}
 fn changed(&mut self){self.dirty=true;self.rebuild=true;self.rebuild_at=Instant::now()+Duration::from_millis(100);self.mask_dirty=true;}
 fn handle(&mut self,event:platform::Event){match event{platform::Event::Status(s)=>self.status=s,platform::Event::Loaded(kind,bytes)=>{let result=if kind==-2{serde_json::from_slice::<Project>(&bytes).map_err(engine::err).and_then(|p|{p.validate()?;self.project=p;self.selected=0;Ok(())})}else if kind==-3{serde_json::from_slice::<Vec<UserPreset>>(&bytes).map_err(engine::err).and_then(|p|{if p.len()>100{return Err("Слишком много пресетов".into())}self.presets=p;Ok(())})}else{Sprite::load(&bytes).map(|s|{if kind<0{self.project.source=s}else if let Some(l)=self.project.layers.get_mut(kind as usize){l.own=Some(s)}})};match result{Ok(())=>{self.time=0.;self.playing=false;self.changed();self.status="Файл открыт".into()},Err(e)=>self.status=e}}}}
 fn open(&mut self,k:i32){match platform::open(k){Ok(Some(e))=>self.handle(e),Ok(None)=>{},Err(e)=>self.status=e}}
 fn save_json(&mut self,library:bool){let result=if library{serde_json::to_vec_pretty(&self.presets)}else{serde_json::to_vec(&self.project)}.map_err(engine::err).and_then(|b|platform::save(if library{"destroy-presets.json"}else{"destroy-native-project.json"},"application/json",b));if let Err(e)=result{self.status=e}}
 fn export(&mut self,fmt:&str){if self.job.is_some(){return}self.playing=false;let p=self.project.clone();let time=self.time;let format=fmt.to_owned();let (tx,rx)=mpsc::channel();let cancel=Arc::new(AtomicBool::new(false));let progress=Arc::new(AtomicUsize::new(0));let c=cancel.clone();let pr=progress.clone();std::thread::spawn(move||{let r=engine::export(&p,&format,time,|i,n|{pr.store(i*100/n.max(1),Ordering::Relaxed);!c.load(Ordering::Relaxed)});let _=tx.send(r);});let (name,mime)=match fmt{"gif"=>("destroy-layers.gif","image/gif"),"atlas"=>("destroy-atlas.png","image/png"),_=>("destroy-frame.png","image/png")};self.job=Some(ExportJob{cancel,progress,rx,name:name.into(),mime:mime.into()});self.status="Экспорт…".into();}
 fn poll_export(&mut self){let done=self.job.as_ref().and_then(|j|match j.rx.try_recv(){Ok(v)=>Some(v),Err(mpsc::TryRecvError::Disconnected)=>Some(Err("Ошибка фонового экспорта".into())),Err(_)=>None});if let Some(r)=done{let j=self.job.take().unwrap();match r.and_then(|b|platform::save(&j.name,&j.mime,b)){Ok(())=>self.status="Экспорт подготовлен".into(),Err(e)=>self.status=e}}}
 fn refresh(&mut self,ctx:&egui::Context){let now=Instant::now();if self.rebuild&&self.engine.is_some()&&now<self.rebuild_at{return}if self.rebuild{self.engine=None;match Engine::new(&self.project){Ok(e)=>self.engine=Some(e),Err(e)=>{self.status=e;self.engine=None}}self.rebuild=false;}if self.dirty&&now.duration_since(self.rendered_at)>=Duration::from_millis(1000/self.preview_fps as u64){if let Some(e)=&self.engine{e.render_into(self.time,&mut self.preview,&mut self.scratch);let im=&self.preview;let ci=egui::ColorImage::from_rgba_unmultiplied([im.width() as usize,im.height() as usize],im.as_raw());if let Some(t)=&mut self.texture{t.set(ci,TextureOptions::NEAREST)}else{self.texture=Some(ctx.load_texture("scene",ci,TextureOptions::NEAREST));}}self.rendered_at=Instant::now();self.dirty=false;}}


 fn toolbar(&mut self,ui:&mut egui::Ui,wide:bool){
  ui.horizontal(|ui|{
   ui.label(egui::RichText::new("Destroy FX").strong().size(19.));
   ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
    ui.menu_button("Меню",|ui|{
     if ui.button("Открыть проект").clicked(){self.open(-2);ui.close_menu();}
     if ui.button("Сохранить проект").clicked(){self.save_json(false);ui.close_menu();}
     if ui.button("Демо-проект").clicked(){self.project=Project::demo();self.selected=0;self.time=0.;self.playing=false;self.changed();ui.close_menu();}
     if ui.button(if self.dark{"Светлая тема"}else{"Тёмная тема"}).clicked(){self.dark=!self.dark;apply_theme(ui.ctx(),self.dark);ui.close_menu();}
     if ui.button("Импорт пресетов").clicked(){self.open(-3);ui.close_menu();}
     if ui.button("Экспорт пресетов").clicked(){self.save_json(true);ui.close_menu();}
    });
    if ui.button("Спрайт +").clicked(){self.open(-1);}
    if wide&&ui.button("Экспорт").clicked(){self.page=Page::Export;}
   });
  });
 }
 fn timeline(&mut self,ui:&mut egui::Ui){
  let end=self.project.duration();
  ui.horizontal_wrapped(|ui|{
   if ui.add(egui::Button::new(egui::RichText::new(if self.playing{"Пауза"}else{"Пуск"}).strong().color(Color32::from_rgb(28,24,20))).fill(AMBER)).clicked(){if self.time>=end{self.time=0.;}self.playing=!self.playing;self.last=Instant::now();self.dirty=true;}
   if ui.button("0").on_hover_text("В начало").clicked(){self.playing=false;self.time=0.;self.dirty=true;}
   if ui.button("<").on_hover_text("Предыдущий кадр").clicked(){self.playing=false;self.time=(self.time-1./self.project.fps as f32).max(0.);self.dirty=true;}
   if ui.button(">").on_hover_text("Следующий кадр").clicked(){self.playing=false;self.time=(self.time+1./self.project.fps as f32).min(end);self.dirty=true;}
   ui.checkbox(&mut self.project.looped,"Цикл");
   ui.label(egui::RichText::new(format!("{:.2} / {:.2} с",self.time,end)).monospace());
  });
  ui.spacing_mut().slider_width=(ui.available_width()-12.).max(60.);
  if safe_slider(ui,"timeline",&mut self.time,0.0..=end,false){self.playing=false;self.dirty=true;}
  ui.horizontal(|ui|{ui.small("0 с");ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.small(format!("{:.1} с",end));});});
 }
 fn scene(&mut self,ui:&mut egui::Ui,wide:bool){
  ui.horizontal_wrapped(|ui|{
   ui.label(egui::RichText::new("Сцена").strong().size(15.));
   ui.label(egui::RichText::new(format!("{} × {}",self.project.width,self.project.height)).small());
   
  });
  ui.horizontal_wrapped(|ui|{
   if ui.button("−").clicked(){self.zoom=(self.zoom/1.25).max(0.25);}
   if ui.button(format!("{:.0}%",self.zoom*100.)).on_hover_text("Уместить в область").clicked(){self.zoom=1.;}
   if ui.button("+").clicked(){self.zoom=(self.zoom*1.25).min(4.);}
   ui.checkbox(&mut self.checker,"Сетка");
   egui::ComboBox::from_id_salt("preview_fps").selected_text(format!("{} FPS",self.preview_fps)).show_ui(ui,|ui|{for n in [15,24,30,60]{ui.selectable_value(&mut self.preview_fps,n,n.to_string());}});
  });
  let view_h=if wide{(ui.available_height()-116.).max(100.)}else{(ui.available_height()-116.).max(100.)};
  let view_w=ui.available_width().max(1.);
  egui::Frame::new().fill(Color32::from_rgb(13,15,19)).corner_radius(10).inner_margin(6).show(ui,|ui|{
   egui::ScrollArea::both().id_salt("scene_scroll").max_height(view_h).max_width(view_w-12.).auto_shrink([false,false]).show(ui,|ui|{
    if let Some(t)=&self.texture{
     let size=t.size_vec2();let scale=((view_w-20.)/size.x).min((view_h-16.)/size.y).max(0.01)*self.zoom;
     let image_size=size*scale;let area=egui::vec2(image_size.x.max(view_w-20.),image_size.y.max(view_h-16.));
     let (rect,_)=ui.allocate_exact_size(area,egui::Sense::hover());let image_rect=egui::Rect::from_center_size(rect.center(),image_size);
     let p=ui.painter().with_clip_rect(ui.clip_rect());p.rect_filled(rect,0.,Color32::from_rgb(13,15,19));p.rect_filled(image_rect,0.,Color32::from_rgb(30,33,39));
     if self.checker{let visible=image_rect.intersect(ui.clip_rect());if visible.is_positive(){let tile=12.;let x0=((visible.left()-image_rect.left())/tile).floor().max(0.) as i32;let y0=((visible.top()-image_rect.top())/tile).floor().max(0.) as i32;let x1=((visible.right()-image_rect.left())/tile).ceil() as i32;let y1=((visible.bottom()-image_rect.top())/tile).ceil() as i32;for y in y0..y1{for x in x0..x1{if (x+y)%2==0{let r=egui::Rect::from_min_size(image_rect.min+egui::vec2(x as f32*tile,y as f32*tile),egui::vec2(tile,tile)).intersect(image_rect);p.rect_filled(r,0.,Color32::from_rgb(43,47,54));}}}}}
     p.image(t.id(),image_rect,egui::Rect::from_min_max(egui::Pos2::ZERO,egui::pos2(1.,1.)),Color32::WHITE);
    }else{ui.allocate_space(egui::vec2(view_w-20.,view_h-16.));}
   });
  });
  self.timeline(ui);
 }
 fn export_panel(&mut self,ui:&mut egui::Ui){
  ui.heading("Экспорт");
  ui.label(egui::RichText::new("Вся композиция • все включённые слои").weak());
  card(ui,false,|ui|{
   ui.strong("Размер кадра");
   ui.horizontal_wrapped(|ui|{let a=ui.add(egui::DragValue::new(&mut self.project.width).range(64..=1024)).changed();ui.label("×");let b=ui.add(egui::DragValue::new(&mut self.project.height).range(64..=1024)).changed();ui.label("px");if a||b{self.changed();}});
   ui.horizontal_wrapped(|ui|{ui.label("FPS экспорта");egui::ComboBox::from_id_salt("export_fps").selected_text(self.project.fps.to_string()).show_ui(ui,|ui|{for n in [6,12,16,24,30]{ui.selectable_value(&mut self.project.fps,n,n.to_string());}});ui.checkbox(&mut self.project.looped,"Цикл");});
   ui.small(format!("Кадров: {}",(self.project.duration()*self.project.fps as f32).ceil() as u32));
  });
  for (fmt,title,desc) in [("gif","GIF всей сцены","Анимация с прозрачностью"),("png","PNG кадра","Текущий кадр"),("atlas","PNG атлас","Последовательность кадров на одном листе")]{
   card(ui,false,|ui|{ui.strong(title);ui.small(desc);if ui.add_enabled(self.job.is_none(),egui::Button::new("Сохранить").min_size(egui::vec2(ui.available_width(),34.))).clicked(){self.export(fmt);}});
  }
  self.export_progress(ui);
 }
 fn export_progress(&mut self,ui:&mut egui::Ui){if let Some(j)=&self.job{ui.add(egui::ProgressBar::new(j.progress.load(Ordering::Relaxed) as f32/100.).show_percentage());if ui.button("Отменить экспорт").clicked(){j.cancel.store(true,Ordering::Relaxed);}}}
 fn layers(&mut self,ui:&mut egui::Ui,mobile:bool){
  ui.horizontal(|ui|{ui.heading("Слои");ui.label(egui::RichText::new(format!("{}/8",self.project.layers.len())).weak());});
  ui.horizontal_wrapped(|ui|{egui::ComboBox::from_id_salt("add_kind").selected_text(self.new_kind.name()).show_ui(ui,|ui|{for k in [Kind::Fx,Kind::Destroy,Kind::Chroma]{ui.selectable_value(&mut self.new_kind,k,k.name());}});if ui.add_enabled(self.project.layers.len()<8,egui::Button::new("+ Слой")).clicked(){self.project.layers.push(Layer::new(self.new_kind));self.selected=self.project.layers.len()-1;self.changed();}});
  ui.small("Нижние отрисовываются первыми");
  let mut action=None;let mut change=false;let count=self.project.layers.len();
  if count==0{ui.label("Добавьте слой для начала работы.");}
  for (i,l) in self.project.layers.iter_mut().enumerate().rev(){ui.push_id(i,|ui|{card(ui,i==self.selected,|ui|{
   ui.horizontal(|ui|{
    change|=ui.checkbox(&mut l.enabled,"").on_hover_text("Включить слой").changed();
    if ui.selectable_label(i==self.selected,egui::RichText::new(&l.name).strong()).clicked(){self.selected=i;self.mask_dirty=true;}
   });
   ui.label(egui::RichText::new(format!("{} · {}",l.kind.name(),if l.own.is_some(){"Свой спрайт"}else{"Общий спрайт"})).small().weak());
   ui.horizontal_wrapped(|ui|{
    change|=ui.checkbox(&mut l.sprite,"Спрайт").changed();
    if l.kind==Kind::Chroma{change|=ui.checkbox(&mut l.color,"Цвет").changed()}else{change|=ui.checkbox(&mut l.fracture,"Дробление").changed();change|=ui.checkbox(&mut l.effects,"Частицы").changed();}
    change|=ui.checkbox(&mut l.pixel,"Пиксели").changed();
   });
   ui.horizontal_wrapped(|ui|{
    if ui.add_enabled(i+1<count,egui::Button::new("↑")).on_hover_text("Выше в стеке").clicked(){action=Some((i,1));}
    if ui.add_enabled(i>0,egui::Button::new("↓")).on_hover_text("Ниже в стеке").clicked(){action=Some((i,0));}
    if ui.add_enabled(count<8,egui::Button::new("Копия")).clicked(){action=Some((i,2));}
    if ui.button("Удалить").clicked(){action=Some((i,3));}
   });
   if mobile&&ui.button("Настроить").clicked(){self.selected=i;self.mask_dirty=true;self.page=Page::Settings;}
  });});}
  if let Some((i,a))=action{match a{0=>{self.project.layers.swap(i,i-1);self.selected=i-1;},1=>{self.project.layers.swap(i,i+1);self.selected=i+1;},2=>{let mut l=self.project.layers[i].clone();l.name.push_str(" · копия");self.project.layers.insert(i+1,l);self.selected=i+1;},_=>{self.project.layers.remove(i);self.selected=i.min(self.project.layers.len().saturating_sub(1));}}change=true;}if change{self.changed();}
 }
 fn settings(&mut self,ui:&mut egui::Ui){let i=self.selected;ui.heading("Настройки");if i>=self.project.layers.len(){ui.label("Выберите или добавьте слой.");return}ui.label(egui::RichText::new(&self.project.layers[i].name).strong());ui.horizontal_wrapped(|ui|{if ui.button("Другой спрайт").clicked(){self.open(i as i32)}if ui.button("Общий спрайт").clicked(){self.project.layers[i].own=None;self.changed();}ui.label(if self.project.layers[i].own.is_some(){"Собственное изображение"}else{"Общее изображение"});});
 let mut change=false;let mut save=false;let mut chosen=None;let l=&mut self.project.layers[i];ui.label("Название слоя");let _=ui.add_sized([ui.available_width(),30.],egui::TextEdit::singleline(&mut l.name));let kind=l.kind;let names:&[&str]=match kind{Kind::Chroma=>&SCHEMES,Kind::Destroy=>&BLAST_PRESETS,Kind::Fx=>&PRESETS};egui::ComboBox::from_id_salt("builtin_preset").selected_text("Встроенные пресеты").width(ui.available_width().min(300.)).show_ui(ui,|ui|{for (j,n) in names.iter().enumerate(){if ui.button(*n).clicked(){l.apply_preset(j);change=true;}}});egui::ComboBox::from_id_salt("user_preset").selected_text("Мои пресеты").show_ui(ui,|ui|{for (j,p) in self.presets.iter().enumerate(){if p.kind==kind&&ui.button(&p.name).clicked(){chosen=Some(j);}}});if let Some(j)=chosen{l.params=self.presets[j].params.clone();l.targets=self.presets[j].targets;change=true;}ui.horizontal_wrapped(|ui|{ui.text_edit_singleline(&mut self.preset_name);if ui.button("Сохранить пресет").clicked(){save=true;}});if save&&!self.preset_name.trim().is_empty(){let name=self.preset_name.trim().to_owned();if let Some(p)=self.presets.iter_mut().find(|p|p.name==name&&p.kind==kind){p.params=l.params.clone();p.targets=l.targets;}else if self.presets.len()<100{self.presets.push(UserPreset{name,kind,params:l.params.clone(),targets:l.targets});}self.status="Пресет сохранён в библиотеке сессии".into();}
 ui.label("Непрозрачность");change|=safe_slider(ui,("opacity",i),&mut l.opacity,0.0..=1.0,true);let p=&mut l.params;
 macro_rules! s{($ui:ident,$field:ident,$range:expr,$name:expr)=>{{ $ui.label(egui::RichText::new($name).small());$ui.spacing_mut().slider_width=($ui.available_width()-65.).max(45.);change|=safe_slider($ui,(stringify!($field),i),&mut p.$field,$range,true);}};}
 s!(ui,scale,0.25..=2.0,"Масштаб");s!(ui,pixel,1..=16,"Пиксельный блок");
 if kind==Kind::Chroma{s!(ui,hue,0.0..=359.0,"Тон");s!(ui,saturation,0.0..=2.0,"Насыщенность");s!(ui,strength,0.0..=1.0,"Сила перекраски");}else if kind==Kind::Destroy{
 ui.collapsing("Разрушение объекта",|ui|{
  s!(ui,chunks,8..=240,"Фрагменты");s!(ui,power,10.0..=300.0,"Сила разлёта");s!(ui,delay,0.0..=10.0,"Отсрочка");s!(ui,duration,0.5..=12.0,"Длительность");s!(ui,speed,0.2..=4.0,"Скорость");s!(ui,seed,1..=999999,"Seed");
  ui.label("Центр X");change|=safe_slider(ui,("blast_x",i),&mut p.origin[0],0.0..=1.0,true);ui.label("Центр Y");change|=safe_slider(ui,("blast_y",i),&mut p.origin[1],0.0..=1.0,true);
  let b=&mut p.blast;let names=["Осколки","Полосы","Распыление","Плитка"];egui::ComboBox::from_id_salt(("pattern",i)).selected_text(names[b.pattern.min(3) as usize]).show_ui(ui,|ui|{for(j,n)in names.iter().enumerate(){change|=ui.selectable_value(&mut b.pattern,j as u8,*n).changed();}});
  let names=["Радиально","Вверх","Вниз","Влево","Вправо"];egui::ComboBox::from_id_salt(("direction",i)).selected_text(names[b.direction.min(4) as usize]).show_ui(ui,|ui|{for(j,n)in names.iter().enumerate(){change|=ui.selectable_value(&mut b.direction,j as u8,*n).changed();}});
 });
 macro_rules! bs{($ui:ident,$field:ident,$range:expr,$name:expr)=>{{$ui.label($name);change|=safe_slider($ui,("blast",stringify!($field),i),&mut p.blast.$field,$range,true);}};}
 egui::CollapsingHeader::new("Огненное облако и дым").default_open(true).show(ui,|ui|{
 bs!(ui,fire,0.0..=2.0,"Огненное облако");bs!(ui,smoke,0.0..=2.0,"Дым");bs!(ui,sparks,0.0..=2.0,"Искры");bs!(ui,burn,0.0..=2.0,"Горение обломков");s!(ui,shock,0.0..=2.0,"Ударная волна");bs!(ui,dust,0.0..=2.0,"Пыль");bs!(ui,energy,0.0..=2.0,"Энергия");bs!(ui,cloud_size,0.3..=1.8,"Размер облака");bs!(ui,cloud_detail,0.3..=1.6,"Плотность клубов");bs!(ui,buoyancy,0.0..=2.0,"Подъём дыма");bs!(ui,flash,0.0..=2.0,"Яркость вспышки");bs!(ui,trails,0.0..=2.0,"Длина следов");bs!(ui,contrast,0.0..=2.0,"Контраст дыма");
 });
 ui.collapsing("Физика и поведение",|ui|{
 s!(ui,gravity,0.0..=400.0,"Гравитация");s!(ui,drag,0.0..=2.0,"Сопротивление");s!(ui,spin,0.0..=25.0,"Вращение");s!(ui,bounce,0.0..=1.0,"Отскок");bs!(ui,radius,0.12..=0.8,"Радиус");bs!(ui,lift,0.0..=1.5,"Подъём");bs!(ui,propagation,0.0..=1.5,"Распространение");bs!(ui,debris,0.0..=1.0,"Видимость обломков");bs!(ui,life,0.2..=2.0,"Длительность эффектов");bs!(ui,char_amount,0.0..=1.0,"Обугливание");change|=ui.checkbox(&mut p.blast.floor,"Пол").changed();change|=ui.checkbox(&mut p.blast.fade,"Затухание").changed();
 });
 ui.collapsing("Жидкость",|ui|{s!(ui,liquid,0..=1000,"Количество капель");s!(ui,liquid_size,0.5..=10.0,"Размер капель");let mut col=Color32::from_rgb(p.color[0],p.color[1],p.color[2]);if ui.color_edit_button_srgba(&mut col).changed(){p.color=[col.r(),col.g(),col.b()];change=true;}});
 }else{
 ui.collapsing("Физика и время",|ui|{s!(ui,duration,0.5..=12.0,"Длительность, с");s!(ui,delay,0.0..=10.0,"Отсрочка, с");s!(ui,speed,0.2..=4.0,"Скорость ×");s!(ui,power,10.0..=300.0,"Импульс");s!(ui,gravity,0.0..=400.0,"Гравитация");s!(ui,spin,0.0..=25.0,"Вращение");s!(ui,bounce,0.0..=1.0,"Отскок");s!(ui,drag,0.0..=2.0,"Сопротивление");s!(ui,chunks,1..=240,"Фрагменты");s!(ui,seed,1..=999999,"Seed");ui.label("Центр X");change|=safe_slider(ui,("origin_x",i),&mut p.origin[0],0.0..=1.0,true);ui.label("Центр Y");change|=safe_slider(ui,("origin_y",i),&mut p.origin[1],0.0..=1.0,true);});
 ui.collapsing("Частицы и эффекты",|ui|{s!(ui,particles,0..=1000,"Частицы");s!(ui,particle_size,0.5..=10.0,"Размер частиц");s!(ui,random_size,0.0..=1.0,"Разброс размера");s!(ui,disappear,0.0..=100.0,"Исчезновение, %");s!(ui,liquid,0..=1000,"Жидкость");s!(ui,liquid_size,0.5..=10.0,"Размер капель");s!(ui,liquid_random,0.0..=1.0,"Разброс размера капель");s!(ui,shock,0.0..=2.0,"Ударная волна");s!(ui,flow,0..=200,"Количество струй");s!(ui,stream_width,0.5..=8.0,"Толщина струй");s!(ui,stream_speed,10.0..=180.0,"Скорость струй");s!(ui,stream_duration,0.0..=8.0,"Длительность истечения, с");s!(ui,fire,0..=500,"Искры");s!(ui,smoke,0..=500,"Дым");let mut col=Color32::from_rgb(p.color[0],p.color[1],p.color[2]);if ui.color_edit_button_srgba(&mut col).changed(){p.color=[col.r(),col.g(),col.b()];change=true;}});
 ui.collapsing("Края и маска разрушения",|ui|{s!(ui,edge_noise,0.0..=1.0,"Рваность краёв");s!(ui,edge_depth,0..=5,"Глубина краёв, px");let names=["Нет","Шум","Шахматная","Полосы","Трещины","Радиальная"];egui::ComboBox::from_id_salt("damage_mask").selected_text(names[p.mask_mode.min(5) as usize]).show_ui(ui,|ui|{for (i,name) in names.iter().enumerate(){change|=ui.selectable_value(&mut p.mask_mode,i as u8,*name).changed();}});s!(ui,mask_size,1..=32,"Ячейка маски, px");s!(ui,mask_density,0.0..=1.0,"Плотность маски");});
 ui.collapsing("Зоны разрушения",|ui|{ui.horizontal(|ui|{if ui.button("Все").clicked(){l.targets=[true;9];change=true}if ui.button("Снять все").clicked(){l.targets=[false;9];change=true}});for (j,n) in ZONES.iter().enumerate(){change|=ui.checkbox(&mut l.targets[j],*n).changed();}});}
 if change{self.changed();}
 ui.horizontal_wrapped(|ui|{if ui.button("Экспорт пресетов").clicked(){self.save_json(true)}if ui.button("Импорт пресетов").clicked(){self.open(-3)}});
 if kind==Kind::Fx{ui.collapsing("Разметка зон",|ui|self.mask_editor(ui));}
 }
 fn mask_editor(&mut self,ui:&mut egui::Ui){let i=self.selected;ui.horizontal_wrapped(|ui|{egui::ComboBox::from_id_salt("zone").selected_text(ZONES[self.zone]).show_ui(ui,|ui|{for (j,n) in ZONES.iter().enumerate(){ui.selectable_value(&mut self.zone,j,*n);}});ui.add(egui::DragValue::new(&mut self.brush).range(1..=30).prefix("Кисть "));});let src=self.project.layers[i].own.as_mut().unwrap_or(&mut self.project.source);let colors=[[0,0,0],[255,80,80],[80,220,110],[80,150,255],[240,210,65],[180,80,230],[50,210,210],[230,140,60],[200,200,200]];if self.mask_dirty{if let Ok(mut im)=src.decode(){for (j,c) in im.pixels_mut().enumerate(){let z=src.zones[j] as usize;if z>0&&c[3]>0{for k in 0..3{c[k]=((c[k] as u16+colors[z][k] as u16)/2) as u8;}}}let ci=egui::ColorImage::from_rgba_unmultiplied([im.width() as usize,im.height() as usize],im.as_raw());if let Some(t)=&mut self.mask_texture{t.set(ci,TextureOptions::NEAREST)}else{self.mask_texture=Some(ui.ctx().load_texture("mask",ci,TextureOptions::NEAREST));}self.mask_dirty=false;}}
 if let Some(t)=&self.mask_texture{let size=t.size_vec2();let scale=(ui.available_width()/size.x).min(300./size.y);let resp=ui.add(egui::Image::new((t.id(),size*scale)).sense(egui::Sense::click_and_drag()));if (resp.clicked()||resp.dragged())&&resp.interact_pointer_pos().is_some(){let pos=resp.interact_pointer_pos().unwrap();let x=((pos.x-resp.rect.left())/resp.rect.width()*src.width as f32) as i32;let y=((pos.y-resp.rect.top())/resp.rect.height()*src.height as f32) as i32;let r=self.brush as i32;for yy in (y-r).max(0)..=(y+r).min(src.height as i32-1){for xx in (x-r).max(0)..=(x+r).min(src.width as i32-1){if (xx-x)*(xx-x)+(yy-y)*(yy-y)<=r*r{src.zones[(yy as u32*src.width+xx as u32) as usize]=self.zone as u8;}}}self.changed();}}
 }
}

impl eframe::App for Editor{
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
  while let Some(e)=platform::poll(){self.handle(e)}self.poll_export();
  let now=Instant::now();
  if self.playing{self.time+=(now-self.last).as_secs_f32().min(0.1);let end=self.project.duration();if self.time>=end{if self.project.looped{self.time%=end}else{self.time=end;self.playing=false}}self.dirty=true;}
  self.last=now;self.refresh(ctx);
  let wide=!cfg!(target_os="android")&&ctx.screen_rect().width()>=1000.;
  egui::TopBottomPanel::top("app_toolbar").show(ctx,|ui|{#[cfg(target_os="android")]ui.add_space(30.);self.toolbar(ui,wide);});
  egui::TopBottomPanel::bottom("app_status").show(ctx,|ui|{
   if !wide{ui.columns(4,|cols|{for (col,(page,title)) in cols.iter_mut().zip([(Page::Scene,"Сцена"),(Page::Layers,"Слои"),(Page::Settings,"Эффекты"),(Page::Export,"Экспорт")]){let selected=self.page==page;let fill=if selected{col.visuals().selection.bg_fill}else{col.visuals().widgets.inactive.bg_fill};if col.add_sized([col.available_width(),34.],egui::Button::new(egui::RichText::new(title).size(12.).color(if selected&&self.dark{AMBER}else if self.dark{Color32::from_rgb(225,230,238)}else{Color32::from_rgb(35,40,47)})).fill(fill).corner_radius(8)).clicked(){self.page=page;}}});}
   if self.status!="Готово"{ui.label(egui::RichText::new(&self.status).small());}
   if self.job.is_some()&&self.page!=Page::Export{self.export_progress(ui);}
   #[cfg(target_os="android")]ui.add_space(28.);
  });
  if wide{
   egui::SidePanel::left("layers_panel").resizable(true).default_width(250.).min_width(210.).max_width(350.).show(ctx,|ui|{egui::ScrollArea::vertical().id_salt("layers_scroll").show(ui,|ui|self.layers(ui,false));});
   egui::SidePanel::right("inspector_panel").resizable(true).default_width(310.).min_width(255.).max_width(420.).show(ctx,|ui|{
    ui.horizontal(|ui|{if ui.selectable_label(self.page!=Page::Export,"Эффекты").clicked(){self.page=Page::Settings;}if ui.selectable_label(self.page==Page::Export,"Экспорт").clicked(){self.page=Page::Export;}});
    egui::ScrollArea::vertical().id_salt("inspector_scroll").show(ui,|ui|{if self.page==Page::Export{self.export_panel(ui)}else{self.settings(ui)}});
   });
   egui::CentralPanel::default().show(ctx,|ui|self.scene(ui,true));
  }else{
   egui::CentralPanel::default().show(ctx,|ui|{match self.page{
    Page::Scene=>self.scene(ui,false),
    Page::Layers=>{egui::ScrollArea::vertical().id_salt("mobile_layers").show(ui,|ui|self.layers(ui,true));},
    Page::Settings=>{egui::ScrollArea::vertical().id_salt("mobile_settings").show(ui,|ui|self.settings(ui));},
    Page::Export=>{egui::ScrollArea::vertical().id_salt("mobile_export").show(ui,|ui|self.export_panel(ui));},
   }});
  }
  if self.dirty||self.playing||self.job.is_some(){ctx.request_repaint_after(Duration::from_millis(1000/self.preview_fps as u64));}
 }
}
#[cfg(target_os="android")]
#[no_mangle]
fn android_main(app:android_activity::AndroidApp){platform::init(app.clone());let options=eframe::NativeOptions{android_app:Some(app),..Default::default()};let _=eframe::run_native("Destroy FX",options,Box::new(|cc|Ok(Box::new(Editor::new(cc)))));}
