use image::{Rgba, RgbaImage, imageops::FilterType};
use serde::{Serialize, Deserialize};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::io::Cursor;
use crate::particle_assets::{TILES,choose_variant};
use crate::explosion::{Blast,Explosion};
pub type Result<T> = std::result::Result<T, String>;
pub const ZONES: [&str;9] = ["Без зоны","Голова","Туловище","Левая рука","Правая рука","Левая нога","Правая нога","Оружие","Шлем"];
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Kind { Fx, Destroy, Chroma }
impl Kind { pub fn name(self)-> &'static str { match self {Self::Fx=>"Destroy FX",Self::Destroy=>"Разрушитель",Self::Chroma=>"Хрома"} } }
#[derive(Clone, Serialize, Deserialize)]
pub struct Sprite { pub png: String, pub zones: Vec<u8>, pub width:u32, pub height:u32 }
impl Sprite {
 pub fn from_image(im:RgbaImage)->Result<Self>{let (w,h)=im.dimensions();if w==0||h==0{return Err("Пустое изображение".into())} let k=(512.0/w.max(h) as f32).min(1.0);let im=if k<1.0{image::imageops::resize(&im,(w as f32*k).round().max(1.0) as u32,(h as f32*k).round().max(1.0) as u32,FilterType::Nearest)}else{im};let (w,h)=im.dimensions();Ok(Self{png:STANDARD.encode(png(&im)?),zones:vec![0;(w*h) as usize],width:w,height:h})}
 pub fn load(data:&[u8])->Result<Self>{if data.len()>24_000_000{return Err("Файл слишком большой".into())} let reader=image::ImageReader::new(Cursor::new(data)).with_guessed_format().map_err(err)?;let mut reader=reader;let mut limits=image::Limits::default();limits.max_image_width=Some(8192);limits.max_image_height=Some(8192);limits.max_alloc=Some(128*1024*1024);reader.limits(limits);Self::from_image(reader.decode().map_err(err)?.to_rgba8())}
 pub fn decode(&self)->Result<RgbaImage>{let bytes=STANDARD.decode(&self.png).map_err(err)?;let im=image::load_from_memory_with_format(&bytes,image::ImageFormat::Png).map_err(err)?.to_rgba8();if im.dimensions()!=(self.width,self.height)||self.zones.len()!=(self.width*self.height) as usize{return Err("Некорректный спрайт".into())}Ok(im)}
}
pub fn err(e:impl std::fmt::Display)->String{e.to_string()}
pub fn png(im:&RgbaImage)->Result<Vec<u8>>{let mut b=Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(im.clone()).write_to(&mut b,image::ImageFormat::Png).map_err(err)?;Ok(b.into_inner())}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {pub duration:f32,pub delay:f32,pub speed:f32,pub power:f32,pub gravity:f32,pub spin:f32,pub bounce:f32,pub chunks:u32,pub particles:u32,pub particle_size:f32,pub random_size:f32,pub disappear:f32,pub liquid:u32,pub liquid_size:f32,pub fire:u32,pub smoke:u32,pub pixel:u32,pub hue:f32,pub saturation:f32,pub strength:f32,pub scheme:u8,pub seed:u64,pub scale:f32,pub origin:[f32;2],pub color:[u8;3],pub flow:u32,pub edge_noise:f32,pub edge_depth:u32,pub mask_mode:u8,pub mask_size:u32,pub mask_density:f32,pub liquid_random:f32,pub shock:f32,pub drag:f32,pub stream_width:f32,pub stream_speed:f32,pub stream_duration:f32,pub blast:Blast}
impl Default for Params{fn default()->Self{Self{duration:4.,delay:0.,speed:1.,power:125.,gravity:180.,spin:8.,bounce:0.45,chunks:20,particles:36,particle_size:2.,random_size:0.65,disappear:100.,liquid:45,liquid_size:2.4,fire:12,smoke:8,pixel:1,hue:180.,saturation:0.8,strength:1.,scheme:2,seed:777,scale:1.,origin:[0.5,0.5],color:[160,30,48],flow:60,edge_noise:0.35,edge_depth:1,mask_mode:0,mask_size:4,mask_density:0.75,liquid_random:0.65,shock:0.4,drag:0.25,stream_width:2.4,stream_speed:70.,stream_duration:2.5,blast:Blast::default()}}}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Layer {pub name:String,pub kind:Kind,pub enabled:bool,pub sprite:bool,pub fracture:bool,pub effects:bool,pub pixel:bool,pub color:bool,pub opacity:f32,pub targets:[bool;9],pub own:Option<Sprite>,pub params:Params}
impl Default for Layer{fn default()->Self{Self::new(Kind::Fx)}}
impl Layer{pub fn new(kind:Kind)->Self{Self{name:kind.name().into(),kind,enabled:true,sprite:true,fracture:true,effects:true,pixel:true,color:true,opacity:1.,targets:[true;9],own:None,params:if kind==Kind::Destroy{Blast::preset(0)}else{Params::default()}}}
 pub fn apply_preset(&mut self,i:usize){if self.kind==Kind::Destroy{let mut p=Blast::preset(i);p.seed=self.params.seed;if i==16{p.seed=42;}self.params=p;return}let mut p=Params::default();p.seed=self.params.seed;match self.kind{Kind::Chroma=>{p.scheme=i.min(7) as u8;self.params.scheme=p.scheme;return},Kind::Fx|Kind::Destroy=>match i{0=>{},1=>{p.chunks=110;p.power=210.;p.fire=110;p.smoke=70;},2=>{p.liquid=450;p.fire=0;p.smoke=0;p.flow=120;},3=>{p.chunks=150;p.liquid=0;p.fire=0;p.particles=220;},4=>{p.liquid=0;p.fire=50;p.particles=300;p.gravity=240.;},5=>{p.liquid=0;p.fire=0;p.smoke=150;p.gravity=250.;},6=>{p.chunks=40;p.liquid=0;p.fire=80;},7=>{p.gravity=40.;p.spin=20.;p.liquid=0;},8=>{p.color=[50,150,240];p.liquid=400;p.fire=0;},9=>{p.liquid=0;p.fire=150;p.smoke=0;p.color=[70,180,255];},10=>{p.color=[150,220,255];p.liquid=0;p.fire=0;p.particles=160;},11=>{p.pixel=6;p.chunks=100;},12=>{p.chunks=220;p.gravity=50.;p.smoke=120;p.liquid=0;},13=>{p.power=240.;p.particles=60;p.fire=0;p.liquid=0;},14=>{p.delay=0.9;p.fire=100;},15=>{p.liquid=0;p.fire=0;p.smoke=0;p.particles=0;p.flow=0;},16=>{p.chunks=131;p.power=230.;p.gravity=400.;p.duration=2.5;p.disappear=0.;p.pixel=8;p.liquid=0;p.smoke=0;},_=>{}}}self.params=p;}
}
pub const PRESETS: [&str;17]=["Дробление","Бензовоз","Пиксельная кровь","Стекло","Металл","Камень","Дерево","Бумага","Жидкость","Электроразряд","Лёд","8-бит","Распыление","Ударная волна","Каскадный разрыв","Чистый разрыв","ДВИЖУХА"];
pub const BLAST_PRESETS:[&str;17]=["Огненный взрыв","Бензовоз","Пиксельная кровь","Стекло","Металл","Камень","Дерево","Бумага","Жидкость","Электроразряд","Лёд","8-бит","Распыление","Ударная волна","Каскадный разрыв","Чистый разрыв","ДВИЖУХА"];
pub const SCHEMES: [&str;8]=["Комплемент","Аналоговая","Триада","Сплит","Тетрада","Квадрат","Монохром","Сдвиг тона"];
#[derive(Clone,Serialize,Deserialize)]
pub struct Project {pub version:u32,pub source:Sprite,pub layers:Vec<Layer>,pub width:u32,pub height:u32,pub fps:u32,pub looped:bool}
impl Project{
 pub fn demo()->Self{let mut im=RgbaImage::new(48,64);let rects=[(13,2,22,17,[65,90,105,255],1),(17,7,14,7,[27,39,49,255],1),(19,9,10,3,[230,184,80,255],1),(11,20,26,23,[100,146,153,255],2),(4,22,8,27,[81,110,125,255],3),(36,22,8,27,[81,110,125,255],4),(13,43,10,20,[53,79,98,255],5),(25,43,10,20,[53,79,98,255],6)];let mut z=vec![0;48*64];for (x,y,w,h,c,id) in rects{for yy in y..y+h{for xx in x..x+w{im.put_pixel(xx,yy,Rgba(c));z[(yy*48+xx) as usize]=id;}}}let mut source=Sprite::from_image(im).unwrap();source.zones=z;Self{version:1,source,layers:vec![Layer::new(Kind::Fx)],width:384,height:256,fps:12,looped:true}}
 pub fn duration(&self)->f32{self.layers.iter().filter(|l|l.enabled&&l.kind!=Kind::Chroma).map(|l|l.params.duration+l.params.delay).fold(1.,f32::max)}
 pub fn validate(&self)->Result<()>{if self.version!=1||self.layers.len()>8||!(64..=1024).contains(&self.width)||!(64..=1024).contains(&self.height)||![6,12,16,24,30].contains(&self.fps){return Err("Неверный формат проекта".into())}for s in std::iter::once(&self.source).chain(self.layers.iter().filter_map(|l|l.own.as_ref())){if s.width==0||s.height==0||s.width>512||s.height>512||s.png.len()>4_000_000||s.zones.iter().any(|&x|x>8){return Err("Некорректное изображение".into())}s.decode()?;}for l in &self.layers{let p=&l.params;if !p.blast.valid()||!(0.5..=12.).contains(&p.duration)||!(0.0..=10.).contains(&p.delay)||!(0.2..=4.).contains(&p.speed)||p.chunks==0||p.chunks>240||p.particles>1000||p.liquid>1000||p.fire>500||p.smoke>500||p.flow>200||p.pixel==0||p.pixel>32||p.scheme>7||p.mask_mode>5||!(0.5..=8.).contains(&p.stream_width)||!(10.0..=180.).contains(&p.stream_speed)||!(0.0..=8.).contains(&p.stream_duration)||!(1..=32).contains(&p.mask_size)||p.edge_depth>5||!(0.0..=1.0).contains(&p.edge_noise)||!(0.0..=1.0).contains(&p.mask_density)||!(0.0..=1.0).contains(&p.liquid_random)||!(0.0..=2.0).contains(&p.shock)||!(0.0..=2.0).contains(&p.drag)||!(0.0..=100.0).contains(&p.disappear)||!(0.0..=400.0).contains(&p.gravity)||!(0.0..=25.0).contains(&p.spin)||!(0.0..=1.0).contains(&p.bounce)||!(10.0..=300.0).contains(&p.power)||!(0.5..=10.0).contains(&p.particle_size)||!(0.5..=10.0).contains(&p.liquid_size)||!(0.0..=1.0).contains(&p.random_size)||!(0.0..=2.0).contains(&p.saturation)||!(0.0..=1.0).contains(&p.strength)||p.origin.iter().any(|v|!(0.0..=1.0).contains(v))||!(0.25..=2.).contains(&p.scale)||!(0.0..=1.).contains(&l.opacity){return Err("Параметры слоя вне диапазона".into())}}Ok(())}
}
#[derive(Clone)]pub(crate) struct Rng(pub(crate) u64);impl Rng{pub(crate) fn f(&mut self)->f32{self.0=self.0.wrapping_mul(6364136223846793005).wrapping_add(1);((self.0>>40) as f32)/16777216.}}
pub(crate) fn blend(dst:&mut Rgba<u8>,src:Rgba<u8>,opacity:f32){if src[3]==0||opacity<=0.{return}if src[3]==255&&opacity==1.{*dst=src;return}if dst[3]==0{*dst=src;dst[3]=(src[3] as f32*opacity).round() as u8;return}let a=src[3] as f32/255.*opacity;let b=dst[3] as f32/255.;let out=a+b*(1.-a);if out<=0.{return}for k in 0..3{dst[k]=((src[k] as f32*a+dst[k] as f32*b*(1.-a))/out).round() as u8;}dst[3]=(out*255.).round() as u8;}
pub(crate) fn put(im:&mut RgbaImage,x:i32,y:i32,p:Rgba<u8>){if x>=0&&y>=0&&x<im.width() as i32&&y<im.height() as i32{blend(im.get_pixel_mut(x as u32,y as u32),p,1.);}}
fn rgb_hsl(c:&Rgba<u8>)->(f32,f32,f32){let r=c[0] as f32/255.;let g=c[1] as f32/255.;let b=c[2] as f32/255.;let hi=r.max(g).max(b);let lo=r.min(g).min(b);let d=hi-lo;let l=(hi+lo)/2.;if d<1e-5{return (0.,0.,l)}let h=if hi==r{((g-b)/d).rem_euclid(6.)}else if hi==g{(b-r)/d+2.}else{(r-g)/d+4.};(h*60.,d/(1.-(2.*l-1.).abs()).max(0.0001),l)}
fn hsl_rgb(h:f32,s:f32,l:f32)->[f32;3]{let h=h.rem_euclid(360.)/60.;let c=(1.-(2.*l-1.).abs())*s;let x=c*(1.-(h.rem_euclid(2.)-1.).abs());let a=if h<1.{[c,x,0.]}else if h<2.{[x,c,0.]}else if h<3.{[0.,c,x]}else if h<4.{[0.,x,c]}else if h<5.{[x,0.,c]}else{[c,0.,x]};let m=l-c/2.;a.map(|v|(v+m)*255.)}
fn chroma(im:&mut RgbaImage,l:&Layer){let p=&l.params;if l.color{let offsets:&[f32]=match p.scheme{0=>&[0.,180.],1=>&[0.,30.,-30.],2=>&[0.,120.,240.],3=>&[0.,150.,210.],4=>&[0.,60.,180.,240.],5=>&[0.,90.,180.,270.],_=>&[0.]};for c in im.pixels_mut(){if c[3]==0{continue}let(h,s,v)=rgb_hsl(c);if s<0.03{continue}let slot=offsets.iter().min_by(|a,b|((h-**a+180.).rem_euclid(360.)-180.).abs().total_cmp(&((h-**b+180.).rem_euclid(360.)-180.).abs())).copied().unwrap_or(0.);let hh=if p.scheme==7{h+p.hue}else{p.hue+slot};let rgb=hsl_rgb(hh,(s*p.saturation).clamp(0.,1.),v);for k in 0..3{c[k]=(c[k] as f32+(rgb[k]-c[k] as f32)*p.strength*l.opacity).round() as u8;}}}if l.pixel&&p.pixel>1{pixelate(im,p.pixel);}}
fn pixelate(im:&mut RgbaImage,n:u32){let(w,h)=im.dimensions();let n=n.clamp(1,32);for y in (0..h).step_by(n as usize){for x in (0..w).step_by(n as usize){let p=*im.get_pixel((x+n/2).min(w-1),(y+n/2).min(h-1));for yy in y..(y+n).min(h){for xx in x..(x+n).min(w){im.put_pixel(xx,yy,p)}}}}}
struct Fragment{zone:u8,damaged:bool,birth:f32,texture:RgbaImage,offset:[i16;2],outlet:[f32;2],cx:f32,cy:f32,vx:f32,vy:f32,spin:f32,r:f32,bounds:f32,track:Track}
struct Particle{zone:u8,track:Track,size:f32,life:f32,keep:bool,color:[u8;3],tile:usize,angle:f32,spin:f32}
struct Flow{fragment:usize,samples:Vec<JetSample>}
struct JetSample{birth:f32,x:f32,y:f32,vx:f32,vy:f32,width:f32,life:f32}
struct Prepared{explosion:Option<Explosion>,adjustment_before:bool,has_own:bool,layer:Layer,source:RgbaImage,frags:Vec<Fragment>,particles:Vec<Particle>,flows:Vec<Flow>,has_damage:bool,left:f32,top:f32}
fn render_layer(l:&Layer)->Layer{Layer{name:l.name.clone(),kind:l.kind,enabled:l.enabled,sprite:l.sprite,fracture:l.fracture,effects:l.effects,pixel:l.pixel,color:l.color,opacity:l.opacity,targets:l.targets,own:None,params:l.params.clone()}}
pub struct Engine{w:u32,h:u32,base:RgbaImage,layers:Vec<Prepared>,has_object:bool}
impl Engine{
 pub fn new(p:&Project)->Result<Self>{p.validate()?;let base=p.source.decode()?;let mut prepared_base=base.clone();let mut seen_object=false;let mut layers=Vec::new();for l in &p.layers{if !l.enabled||l.opacity<=0.{continue}let s=l.own.as_ref().unwrap_or(&p.source);let has_own=l.own.is_some();let adjustment_before=!seen_object&&l.kind==Kind::Chroma&&l.own.is_none();if adjustment_before&&l.enabled&&l.opacity>0.{chroma(&mut prepared_base,l);}if l.enabled&&l.opacity>0.&&(l.kind!=Kind::Chroma||l.own.is_some()){seen_object=true;}let im=if l.own.is_some(){s.decode()?}else{prepared_base.clone()};let k=(p.width as f32*0.68/im.width() as f32).min(p.height as f32*0.68/im.height() as f32)*l.params.scale;let w=(im.width() as f32*k).round().clamp(1.,p.width as f32) as u32;let h=(im.height() as f32*k).round().clamp(1.,p.height as f32) as u32;let mut im=image::imageops::resize(&im,w,h,FilterType::Nearest);let left=(p.width-w) as f32/2.;let top=(p.height-h) as f32/2.;if l.kind==Kind::Chroma{if l.own.is_some(){chroma(&mut im,l);}layers.push(Prepared{explosion:None,adjustment_before,has_own,layer:render_layer(l),source:im,frags:Vec::new(),particles:Vec::new(),flows:Vec::new(),has_damage:false,left,top});continue}let mut rng=Rng(l.params.seed);let grid=((l.params.chunks as f32).sqrt().ceil() as u32).max(1);
 let mut bins=std::collections::BTreeMap::<(u8,u32,u32),Vec<(i16,i16,Rgba<u8>)>>::new();
 // Build fragment ownership in source pixels: deterministic irregular cells with per-zone boundaries.
 let sw=s.width;let sh=s.height;let mut owner=vec![(0u8,0u32,0u32);(sw*sh) as usize];
 for sy in 0..sh{for sx in 0..sw{let z=if l.kind==Kind::Destroy{0}else{s.zones[(sy*sw+sx) as usize]};let damaged=l.fracture&&(l.kind==Kind::Destroy||l.targets[z as usize])&&(!l.pixel||damage_mask(sx,sy,sw,sh,&l.params));let (cx,cy)=if damaged{if l.kind==Kind::Destroy{blast_cell(sx,sy,sw,sh,&l.params)}else{cell(sx,sy,sw,sh,grid,&l.params)}}else{(0,0)};owner[(sy*sw+sx) as usize]=(z,cx,cy);}}
 for (x,y,c) in im.enumerate_pixels(){if c[3]==0{continue}let sx=(x*sw/w).min(sw-1);let sy=(y*sh/h).min(sh-1);let key=owner[(sy*sw+sx) as usize];let mut color=*c;
 if l.kind==Kind::Fx&&key.1>0&&l.params.edge_depth>0{let mut depth=0;for d in 1..=l.params.edge_depth as i32{let boundary=[(-d,0),(d,0),(0,-d),(0,d)].iter().any(|&(dx,dy)|{let xx=sx as i32+dx;let yy=sy as i32+dy;if xx<0||yy<0||xx>=sw as i32||yy>=sh as i32{return false}let i=(yy as u32*sw+xx as u32) as usize;owner[i]!=key&&im.get_pixel(((xx as u32*w/sw).min(w-1)),((yy as u32*h/sh).min(h-1)))[3]>0});if boundary{depth=l.params.edge_depth+1-d as u32;break}}
 if depth>0{let mix=(depth as f32/(l.params.edge_depth+1) as f32)*0.7;let edge=if key.0==7||key.0==8{[155.,170.,180.]}else{[l.params.color[0] as f32,l.params.color[1] as f32,l.params.color[2] as f32]};for k in 0..3{color[k]=(color[k] as f32*(1.-mix)+edge[k]*mix).round() as u8;}}}
 bins.entry(key).or_default().push((x as i16,y as i16,color));}
 let ox=p.width as f32*l.params.origin[0];let oy=p.height as f32*l.params.origin[1];let mut frags=Vec::new();for (key,mut pixels) in bins{let n=pixels.len() as f32;let cx=(pixels.iter().map(|q|q.0 as f32).sum::<f32>()/n).round();let cy=(pixels.iter().map(|q|q.1 as f32).sum::<f32>()/n).round();let world_x=cx+left;let world_y=cy+top;let mut a=(world_y-oy).atan2(world_x-ox)+(rng.f()-0.5)*0.8;let mut v=l.params.power*(0.5+rng.f()*0.8);let mut birth=0.;let mut lift=v*0.6;if l.kind==Kind::Destroy{let b=&l.params.blast;let u=p.width.min(p.height) as f32;let dist=(world_x-ox).hypot(world_y-oy);let radius=(u*b.radius).max(1.);let falloff=0.28+0.98/(1.+(dist/radius).powf(1.35));let size_factor=(1.-n.sqrt()/(u*0.12)).clamp(0.18,1.);a=match b.direction{1=>-std::f32::consts::FRAC_PI_2,2=>std::f32::consts::FRAC_PI_2,3=>std::f32::consts::PI,4=>0.,_=>a}+(rng.f()-0.5)*0.45;v=u*(0.16+rng.f()*0.42)*(l.params.power/120.)*falloff*(0.65+size_factor*0.85);lift=u*(0.12+b.lift*0.48)*falloff;if b.direction==2{lift*= -0.1;}birth=dist/radius*b.propagation*0.7+rng.f()*b.propagation*0.12;}let mut r=1_f32;let mut bounds=1_f32;for q in &mut pixels{q.0-=cx as i16;q.1-=cy as i16;r=r.max((q.1 as f32).abs());bounds=bounds.max((q.0 as f32).hypot(q.1 as f32));}let min_x=pixels.iter().map(|q|q.0).min().unwrap_or(0);let min_y=pixels.iter().map(|q|q.1).min().unwrap_or(0);let max_x=pixels.iter().map(|q|q.0).max().unwrap_or(0);let max_y=pixels.iter().map(|q|q.1).max().unwrap_or(0);let mut texture=RgbaImage::new((max_x-min_x+1) as u32,(max_y-min_y+1) as u32);for &(x,y,c) in &pixels{texture.put_pixel((x-min_x) as u32,(y-min_y) as u32,c);}let outlet=pixels.iter().max_by_key(|q|q.1).map(|q|[q.0 as f32,q.1 as f32]).unwrap_or([0.,0.]);let vx=a.cos()*v;let vy=a.sin()*v-lift;let spin=(rng.f()-0.5)*l.params.spin;let track=Track::new(world_x,world_y,vx,vy,spin,l.params.gravity,l.params.bounce,l.params.drag,if l.kind==Kind::Destroy&&!l.params.blast.floor{f32::INFINITY}else{p.height as f32*0.9-r},l.params.duration*l.params.speed);frags.push(Fragment{zone:key.0,damaged:key.1>0,birth,texture,offset:[min_x,min_y],outlet,cx:world_x,cy:world_y,vx,vy,spin,r,bounds,track});}
 let damaged:Vec<_>=frags.iter().filter(|f|f.damaged).collect();let has_damage=!damaged.is_empty();let organic:Vec<_>=damaged.iter().copied().filter(|f|f.zone<7).collect();let mut particles=Vec::new();for (n,col,size,smoke,random,first,variants) in [(l.params.particles,[185,176,160],l.params.particle_size,false,l.params.random_size,0,5),(l.params.liquid,l.params.color,l.params.liquid_size,false,l.params.liquid_random,5,3),(l.params.fire,[255,146,42],l.params.particle_size,false,l.params.random_size,8,2),(l.params.smoke,[112,112,118],l.params.particle_size*2.,true,l.params.random_size,10,2)]{if damaged.is_empty()||!l.effects||(l.kind==Kind::Destroy&&first!=5){continue}let sources=if first==5{&organic}else{&damaged};if sources.is_empty(){continue}for i in 0..n{let f=sources[i as usize%sources.len()];let a=rng.f()*std::f32::consts::TAU;let v=(0.2+rng.f())*l.params.power;let keep=rng.f()*100.>=l.params.disappear;let x=f.cx+(rng.f()-0.5)*f.r;let y=f.cy+(rng.f()-0.5)*f.r;let size=(size*(1.+(rng.f()*2.-1.)*random)).max(0.5);let life=0.6+rng.f()*2.5;let track=Track::new(x,y,a.cos()*v+f.vx*0.4,a.sin()*v-v*0.25+f.vy*0.4,0.,if smoke{-25.}else{l.params.gravity*0.7},l.params.bounce,l.params.drag,p.height as f32*0.9,if keep{l.params.duration*l.params.speed}else{life});let (tile,color,size)=if first==0{let a=choose_variant(f.zone,rng.f());(a.tile,a.color,(size*a.size).max(1.5))}else{(first+(rng.f()*variants as f32) as usize,col,size)};let angle=rng.f()*std::f32::consts::TAU;let spin=(rng.f()-0.5)*8.;particles.push(Particle{zone:f.zone,track,size,life,keep,color,tile,angle,spin});}}
 let mut flows=Vec::new();
 if l.kind==Kind::Fx&&!organic.is_empty()&&l.effects&&l.params.flow>0&&l.params.liquid>0&&l.params.stream_duration>0.{
  let mut rng=Rng(l.params.seed.wrapping_add(19));let emitters=((l.params.flow+19)/20).clamp(1,10) as usize;
  let end=(l.params.duration*l.params.speed).min(l.params.stream_duration);
  for i in 0..emitters.min(organic.len()){
   let f=organic[i*organic.len()/emitters.min(organic.len())];let fragment=frags.iter().position(|v|std::ptr::eq(v,f)).unwrap_or(0);let mut samples=Vec::new();
   let dir=(rng.f()-0.5)*0.65;let speed=l.params.stream_speed*(0.9+rng.f()*0.2);
   for j in 0..=((end*90.).floor() as usize){
    let birth=j as f32/90.;let (x,y,rot)=f.track.at(birth);let (sn,cs)=rot.sin_cos();
    let (px,py,_)=f.track.at((birth-1./60.).max(0.));
    let vx=if birth>1./60.{(x-px)*60.}else{f.vx};let vy=if birth>1./60.{(y-py)*60.}else{f.vy};
    let angle=rot+std::f32::consts::FRAC_PI_2+dir+(rng.f()-0.5)*0.14;let pulse=1.+0.10*(birth*19.+i as f32).sin();let speed=speed*pulse;let width=l.params.stream_width*(0.85+rng.f()*0.3);let life=0.48+rng.f()*0.3;
    // The outlet supplies an initial world-space position and velocity only.
    samples.push(JetSample{birth,x:x+f.outlet[0]*cs-f.outlet[1]*sn,y:y+f.outlet[0]*sn+f.outlet[1]*cs,vx:vx*0.65+angle.cos()*speed,vy:vy*0.65+angle.sin()*speed,width,life});
   }
   flows.push(Flow{fragment,samples});
  }
 }
 let explosion=if l.kind==Kind::Destroy&&l.effects{Some(Explosion::new(&l.params))}else{None};layers.push(Prepared{explosion,adjustment_before,has_own,layer:render_layer(l),source:im,frags,particles,flows,has_damage,left,top});}Ok(Self{w:p.width,h:p.height,base,layers,has_object:seen_object})}
 pub fn frame(&self,time:f32)->RgbaImage{let mut out=RgbaImage::new(self.w,self.h);let mut scratch=RgbaImage::new(self.w,self.h);self.render_into(time,&mut out,&mut scratch);out}
 pub fn render_into(&self,time:f32,out:&mut RgbaImage,scratch:&mut RgbaImage){if out.dimensions()!=(self.w,self.h){*out=RgbaImage::new(self.w,self.h);}else{out.as_mut().fill(0);}let mut has=false;for a in &self.layers{let l=&a.layer;if !l.enabled||l.opacity<=0.{continue}let p=&l.params;if l.kind==Kind::Chroma{if a.adjustment_before&&self.has_object{continue}if a.has_own{if l.sprite{overlay(out,&a.source,a.left as i32,a.top as i32,l.opacity);has=true;}}else{if !has&&l.sprite{draw_base(out,&self.base);has=true;}chroma(out,l);}continue}let t=((time-p.delay).max(0.)*p.speed).min(p.duration*p.speed);if scratch.dimensions()!=(self.w,self.h){*scratch=RgbaImage::new(self.w,self.h);}else{scratch.as_mut().fill(0);}let im=&mut *scratch;if t<=0.{if l.sprite{overlay(im,&a.source,a.left as i32,a.top as i32,1.)}}else{let floor=self.h as f32*0.9;if let Some(e)=&a.explosion{e.behind(im,t,p);}if l.kind==Kind::Destroy&&!l.fracture{if l.sprite{overlay(im,&a.source,a.left as i32,a.top as i32,1.);}}else if l.sprite{for f in &a.frags{let(x,y,rot)=f.track.at((t-f.birth).max(0.));let r=f.bounds;if x+r<0.||y+r<0.||x-r>=self.w as f32||y-r>=self.h as f32{continue}if l.kind==Kind::Destroy{let age=(t-f.birth).max(0.);let alpha=if t<f.birth{1.}else{p.blast.debris*if p.blast.fade{((p.duration*p.speed-t)/(p.duration*p.speed*0.22).max(0.15)).clamp(0.,1.)}else{1.}};let char_amount=if l.effects{(age*0.65*p.blast.char_amount*p.blast.burn).clamp(0.,0.8)}else{0.};draw_fragment_tinted(im,f,x,y,rot,alpha,char_amount);}else{draw_fragment(im,f,x,y,rot);}}}if l.effects{if let Some(e)=&a.explosion{if l.fracture{for(i,f)in a.frags.iter().enumerate(){if !f.damaged||t<=f.birth||hash(i as u32,0,p.seed)>p.blast.burn*0.6{continue}for j in (0..=3).rev(){let age=t-f.birth-j as f32*0.055*p.blast.trails;if age<=0.{continue}let(x,y,_)=f.track.at(age);e.burning(im,x,y,age,(f.bounds*0.22).clamp(2.,self.w.min(self.h) as f32*0.025)*(1.+j as f32*0.32),p,i);}}}e.front(im,t,p);}if l.kind==Kind::Fx&&p.shock>0.&&t<0.6&&a.has_damage{let radius=t*p.power*1.5;let alpha=((1.-t/0.6)*p.shock*110.).clamp(0.,255.) as u8;let n=(radius*6.28).ceil().max(12.) as usize;for i in 0..n{let a=i as f32/n as f32*std::f32::consts::TAU;put(im,(self.w as f32*p.origin[0]+a.cos()*radius).round() as i32,(self.h as f32*p.origin[1]+a.sin()*radius).round() as i32,Rgba([255,215,155,alpha]));}}for q in &a.particles{if !q.keep&&t>q.life{continue}let (x,y,_)=q.track.at(t);let alpha=if q.keep{255}else{((1.-t/q.life).clamp(0.,1.)*255.) as u8};stamp_asset(im,q.tile,x,y,q.size,q.angle+q.spin*t,q.color,alpha);}for f in &a.flows{draw_jet(im,f,&a.frags[f.fragment],t,p,floor);}}}if l.pixel&&p.pixel>1{pixelate(im,p.pixel)}overlay(out,im,0,0,l.opacity);has=true;}if !has&&self.layers.is_empty(){draw_base(out,&self.base)}}
}

// Inverse-map every destination pixel into the fragment texture. Forward
// mapping leaves holes whenever a solid texture rotates off the pixel grid.
fn draw_fragment(im:&mut RgbaImage,f:&Fragment,x:f32,y:f32,rot:f32){draw_fragment_tinted(im,f,x,y,rot,1.,0.);}
fn draw_fragment_tinted(im:&mut RgbaImage,f:&Fragment,x:f32,y:f32,rot:f32,opacity:f32,char_amount:f32){
 if opacity<=0.{return}let(sn,cs)=rot.sin_cos();let r=f.bounds+2.;
 let x0=((x-r).floor() as i32).max(0);let y0=((y-r).floor() as i32).max(0);
 let x1=((x+r).ceil() as i32).min(im.width() as i32-1);let y1=((y+r).ceil() as i32).min(im.height() as i32-1);
 for yy in y0..=y1{for xx in x0..=x1{let dx=xx as f32-x;let dy=yy as f32-y;
 let u=(dx*cs+dy*sn).round() as i32-f.offset[0] as i32;
 let v=(-dx*sn+dy*cs).round() as i32-f.offset[1] as i32;
 if u>=0&&v>=0&&u<f.texture.width() as i32&&v<f.texture.height() as i32{let mut p=*f.texture.get_pixel(u as u32,v as u32);if p[3]>0{if char_amount>0.{for(k,d)in [33.,28.,27.].iter().enumerate(){p[k]=(p[k] as f32*(1.-char_amount)+*d*char_amount) as u8;}}blend(im.get_pixel_mut(xx as u32,yy as u32),p,opacity);}}
 }}
}
fn stamp_asset(im:&mut RgbaImage,id:usize,x:f32,y:f32,size:f32,rot:f32,color:[u8;3],alpha:u8){
 if alpha==0{return}let tile=TILES[id%TILES.len()];let h=tile.len() as f32;let w=tile[0].len() as f32;
 let scale=(size*2./w.max(h)).max(0.30);let r=(w.hypot(h)*scale*0.5+1.).ceil() as i32;
 let (sn,cs)=rot.sin_cos();
 for yy in (-r).max(-(y.round() as i32))..=r.min(im.height() as i32-1-y.round() as i32){for xx in (-r).max(-(x.round() as i32))..=r.min(im.width() as i32-1-x.round() as i32){
 let u=((xx as f32*cs+yy as f32*sn)/scale+w*0.5).floor() as i32;
 let v=((-xx as f32*sn+yy as f32*cs)/scale+h*0.5).floor() as i32;
 if u<0||v<0||u>=w as i32||v>=h as i32{continue}
 let shade=tile[v as usize].as_bytes()[u as usize]-b'0';if shade==0{continue}
 let k=[0.,0.45,0.78,1.12,1.45][shade as usize];let c=color.map(|v|(v as f32*k).min(255.) as u8);
 put(im,x.round() as i32+xx,y.round() as i32+yy,Rgba([c[0],c[1],c[2],alpha]));
 }}
}
// Ballistic packets are independent of fragment rotation after birth.
// Stop at the floor rather than flattening every old packet into a moving line.
fn jet_pos(s:&JetSample,t:f32,p:&Params,floor:f32)->[f32;2]{
 let age=(t-s.birth).max(0.);let g=p.gravity;
 let hit=if s.y>=floor&&s.vy>=0.{0.}else if g>0.001{((-s.vy+(s.vy*s.vy+2.*g*(floor-s.y).max(0.)).sqrt())/g).max(0.)}else if s.vy>0.{((floor-s.y)/s.vy).max(0.)}else{f32::INFINITY};
 let a=age.min(hit);
 [s.x+s.vx*a,if age>=hit{floor}else{(s.y+s.vy*a+g*0.5*a*a).min(floor)}]
}
fn jet_segment(im:&mut RgbaImage,a:[f32;2],b:[f32;2],width:f32,col:Rgba<u8>){
 let d=(b[0]-a[0]).hypot(b[1]-a[1]);let n=d.ceil().clamp(1.,128.) as usize;
 let r=((width-1.).max(0.)*0.5).round().clamp(0.,4.) as i32;
 for i in 0..=n{let k=i as f32/n as f32;let x=a[0]+(b[0]-a[0])*k;let y=a[1]+(b[1]-a[1])*k;
 for yy in -r..=r{for xx in -r..=r{put(im,x.round() as i32+xx,y.round() as i32+yy,col);}}}
}
fn draw_jet(im:&mut RgbaImage,f:&Flow,fragment:&Fragment,t:f32,p:&Params,floor:f32){
 let start=f.samples.partition_point(|s|s.birth<t-0.8);
 let end=f.samples.partition_point(|s|s.birth<=t);
 let mut prev:Option<([f32;2],f32,f32)>=None;
 let col=Rgba([p.color[0],p.color[1],p.color[2],255]);
 for s in &f.samples[start..end]{
  let age=t-s.birth;if age>s.life{prev=None;continue}
  let pos=jet_pos(s,t,p,floor);let width=s.width*(1.-age/s.life).clamp(0.25,1.);
  // Draw only a short segment of the packet's own trajectory.
  let tail=jet_pos(s,(t-0.016).max(s.birth),p,floor);
  jet_segment(im,tail,pos,width,col);
  // Only coherent young neighbors form a connected stream. An older or
  // separated packet becomes an independent droplet, never a long chord.
  if let Some((last,last_birth,last_width))=prev{
   let gap=(pos[0]-last[0]).hypot(pos[1]-last[1]);
   if age<0.24&&s.birth-last_birth<0.018&&gap<(width+last_width+4.).min(12.){jet_segment(im,last,pos,(width+last_width)*0.5,col);}
  }
  prev=Some((pos,s.birth,width));
 }
 if t<=p.stream_duration&&t<=fragment.track.end{
  let (x,y,rot)=fragment.track.at(t);let (sn,cs)=rot.sin_cos();
  let outlet=[x+fragment.outlet[0]*cs-fragment.outlet[1]*sn,y+fragment.outlet[0]*sn+fragment.outlet[1]*cs];
  jet_segment(im,outlet,outlet,p.stream_width,col);
  if let Some((last,birth,width))=prev{let gap=(last[0]-outlet[0]).hypot(last[1]-outlet[1]);if t-birth<0.018&&gap<(width+p.stream_width+4.).min(12.){jet_segment(im,last,outlet,p.stream_width,col);}}
 }
}

fn hash(x:u32,y:u32,seed:u64)->f32{let mut n=seed^(x as u64).wrapping_mul(0x9E3779B185EBCA87)^(y as u64).wrapping_mul(0xC2B2AE3D27D4EB4F);n^=n>>33;n=n.wrapping_mul(0xff51afd7ed558ccd);n^=n>>33;((n>>40) as f32)/16777216.}
fn cell(x:u32,y:u32,w:u32,h:u32,grid:u32,p:&Params)->(u32,u32){let fx=(x as f32+0.5)*grid as f32/w as f32;let fy=(y as f32+0.5)*grid as f32/h as f32;let ix=fx.floor() as i32;let iy=fy.floor() as i32;let noise=p.edge_noise;let jx=(hash(x,y,p.seed.wrapping_add(11))-0.5)*noise*0.5;let jy=(hash(x,y,p.seed.wrapping_add(12))-0.5)*noise*0.5;let mut best=f32::INFINITY;let mut out=(1,1);for cy in (iy-1).max(0)..=(iy+1).min(grid as i32-1){for cx in (ix-1).max(0)..=(ix+1).min(grid as i32-1){let dx=fx+jx-cx as f32-0.5-(hash(cx as u32,cy as u32,p.seed)-0.5)*noise;let dy=fy+jy-cy as f32-0.5-(hash(cx as u32,cy as u32,p.seed.wrapping_add(1))-0.5)*noise;let d=dx*dx+dy*dy;if d<best{best=d;out=(cx as u32+1,cy as u32+1);}}}out}
// Jittered grid triangles, strips, dust and regular tiles for object destruction.
fn blast_cell(x:u32,y:u32,w:u32,h:u32,p:&Params)->(u32,u32){
 let b=&p.blast;let n=p.chunks as f32;let aspect=w as f32/h as f32;let triangles=if b.pattern==0{2.}else{1.};
 let cols=if b.pattern==1{(n.sqrt()*1.6).round().max(2.)}else if b.pattern==2{(n.sqrt()*1.8).round().max(4.)}else{(n*aspect/triangles).sqrt().round().max(1.)};
 let rows=(n/cols/triangles).round().max(1.);
 let fx=(x as f32+0.5)*cols/w as f32;let fy=(y as f32+0.5)*rows/h as f32;let cx=fx.floor() as u32;let cy=fy.floor() as u32;
 let sub=if b.pattern==0{let a=fx.fract();let c=fy.fract();if hash(cx,cy,p.seed)<0.5{(a>c) as u32}else{(a+c>1.) as u32}}else{0};
 (cx*2+sub+1,cy+1)
}
fn damage_mask(x:u32,y:u32,w:u32,h:u32,p:&Params)->bool{if p.mask_mode==0{return true}if p.mask_density<=0.{return false}if p.mask_density>=1.{return true}let a=x/p.mask_size;let b=y/p.mask_size;let v=match p.mask_mode{1=>hash(a,b,p.seed),2=>if (a+b)%2==0{0.25}else{0.75},3=>(a%4) as f32/4.,4=>((a+b+((hash(b,0,p.seed)*3.) as u32))%5) as f32/5.,_=>( (x as f32/w as f32-0.5).hypot(y as f32/h as f32-0.5)*1.414).clamp(0.,1.)};v<p.mask_density}
const PHYS_HZ:f32=60.;const CHECKPOINT:usize=30;
#[derive(Clone,Copy)]struct MotionState{x:f32,y:f32,vx:f32,vy:f32,rot:f32,spin:f32,rest:bool}
struct Track{states:Vec<MotionState>,g:f32,b:f32,drag_factor:f32,floor:f32,end:f32}
impl Track{
 fn new(x:f32,y:f32,vx:f32,vy:f32,spin:f32,g:f32,b:f32,drag:f32,floor:f32,end:f32)->Self{
  let mut q=Self{states:vec![MotionState{x,y,vx,vy,rot:0.,spin,rest:false}],g,b,drag_factor:(-drag/PHYS_HZ).exp(),floor,end};
  let mut state=q.states[0];
  let steps=(end*PHYS_HZ).ceil() as usize;
  for i in 1..=steps{q.step(&mut state);if i%CHECKPOINT==0{q.states.push(state);if state.rest{break}}}
  q
 }
 fn step(&self,s:&mut MotionState){if s.rest{return}let dt=1./PHYS_HZ;s.vy+=self.g*dt;s.vx*=self.drag_factor;s.x+=s.vx*dt;s.y+=s.vy*dt;s.rot+=s.spin*dt;if s.y>self.floor{s.y=self.floor;s.vy=-s.vy.abs()*self.b;s.vx*=0.75;s.spin*=0.6;}if s.y>=self.floor&&s.vy.abs()<2.&&s.vx.abs()<2.{s.rest=true;}}
 fn at(&self,t:f32)->(f32,f32,f32){let frame=t.clamp(0.,self.end)*PHYS_HZ;let whole=frame.floor() as usize;let index=(whole/CHECKPOINT).min(self.states.len()-1);let mut s=self.states[index];if !s.rest{for _ in index*CHECKPOINT..whole{self.step(&mut s);if s.rest{break}}}let mut next=s;self.step(&mut next);let f=frame-whole as f32;(s.x+(next.x-s.x)*f,s.y+(next.y-s.y)*f,s.rot+(next.rot-s.rot)*f)}
}
fn overlay(out:&mut RgbaImage,im:&RgbaImage,x:i32,y:i32,opacity:f32){for (xx,yy,c) in im.enumerate_pixels(){let a=x+xx as i32;let b=y+yy as i32;if a>=0&&b>=0&&a<out.width() as i32&&b<out.height() as i32&&c[3]>0{blend(out.get_pixel_mut(a as u32,b as u32),*c,opacity)}}}
fn draw_base(out:&mut RgbaImage,im:&RgbaImage){let(w,h)=out.dimensions();let k=(w as f32*0.72/im.width() as f32).min(h as f32*0.72/im.height() as f32);let im=image::imageops::resize(im,(im.width() as f32*k).round().max(1.) as u32,(im.height() as f32*k).round().max(1.) as u32,FilterType::Nearest);overlay(out,&im,((w-im.width())/2) as i32,((h-im.height())/2) as i32,1.)}
pub fn export(p:&Project,format:&str,time:f32,progress:impl Fn(usize,usize)->bool)->Result<Vec<u8>>{let eng=Engine::new(p)?;if format=="png"{return png(&eng.frame(time))}let n=(p.duration()*p.fps as f32).ceil() as usize;if p.width as u64*p.height as u64*n as u64>32_000_000{return Err("Уменьшите разрешение, FPS или длительность".into())}let mut frame=RgbaImage::new(p.width,p.height);let mut scratch=RgbaImage::new(p.width,p.height);if format=="gif"{let mut buf=Vec::new();let mut rgba=Vec::with_capacity((p.width*p.height*4) as usize);{let mut enc=gif::Encoder::new(&mut buf,p.width as u16,p.height as u16,&[]).map_err(err)?;if p.looped{enc.set_repeat(gif::Repeat::Infinite).map_err(err)?;}for i in 0..n{if !progress(i,n){return Err("Экспорт отменён".into())}eng.render_into(i as f32/p.fps as f32,&mut frame,&mut scratch);rgba.clear();rgba.extend_from_slice(frame.as_raw());let mut f=gif::Frame::from_rgba_speed(p.width as u16,p.height as u16,&mut rgba,10);f.delay=(((i+1)*100+p.fps as usize/2)/p.fps as usize-(i*100+p.fps as usize/2)/p.fps as usize).max(2) as u16;f.dispose=gif::DisposalMethod::Background;enc.write_frame(&f).map_err(err)?;}}Ok(buf)}else{let cols=6.min(n) as u32;let rows=(n as u32+cols-1)/cols;if rows*p.height>8192||cols*p.width>8192{return Err("Атлас слишком большой".into())}let mut out=RgbaImage::new(cols*p.width,rows*p.height);for i in 0..n{if !progress(i,n){return Err("Экспорт отменён".into())}eng.render_into(i as f32/p.fps as f32,&mut frame,&mut scratch);overlay(&mut out,&frame,(i as u32%cols*p.width) as i32,(i as u32/cols*p.height) as i32,1.)}png(&out)}}
#[cfg(test)]mod tests{use super::*;#[test]fn render_and_export(){let mut p=Project::demo();p.width=96;p.height=64;p.fps=6;p.layers[0].params.duration=1.;let e=Engine::new(&p).unwrap();assert_ne!(e.frame(0.),e.frame(0.5));p.layers[0].sprite=false;let e=Engine::new(&p).unwrap();assert!(e.frame(0.).pixels().all(|x|x[3]==0));assert!(e.frame(0.5).pixels().any(|x|x[3]>0));let b=export(&p,"gif",0.,|_,_|true).unwrap();assert_eq!(&b[..6],b"GIF89a");assert_eq!(&export(&p,"png",0.,|_,_|true).unwrap()[..8],b"\x89PNG\r\n\x1a\n");assert!(export(&p,"gif",0.,|_,_|false).is_err());}#[test]fn project_roundtrip(){let mut p=Project::demo();let mut l=p.layers[0].clone();l.own=Some(p.source.clone());l.sprite=false;p.layers.push(l);let q:Project=serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();assert!(q.validate().is_ok());assert!(!q.layers[1].sprite);assert!(q.layers[1].own.is_some());}}

#[cfg(test)]
mod stage_two_tests {
 use super::*;
 #[test]
 fn irregular_cells_and_mask_are_deterministic() {
  let mut p=Project::demo();p.width=128;p.height=96;
  let a=Engine::new(&p).unwrap();let b=Engine::new(&p).unwrap();
  assert_eq!(a.frame(0.45),b.frame(0.45));
  assert!(a.layers[0].frags.iter().any(|f|f.damaged));
  p.layers[0].params.mask_mode=1;p.layers[0].params.mask_density=0.;
  let masked=Engine::new(&p).unwrap();
  assert!(masked.layers[0].frags.iter().all(|f|!f.damaged));
  assert!(masked.layers[0].particles.is_empty());
  assert_ne!(masked.frame(0.),masked.frame(0.45));
  p.layers[0].params.mask_density=1.;
  let full=Engine::new(&p).unwrap();
  assert_eq!(a.frame(0.45),full.frame(0.45));
 }
 #[test]
 fn selected_zones_and_color_order() {
  let mut p=Project::demo();p.width=128;p.height=96;
  p.layers[0].targets=[false;9];p.layers[0].targets[1]=true;
  let a=Engine::new(&p).unwrap();
  assert!(a.layers[0].frags.iter().any(|f|f.damaged));
  assert!(a.layers[0].frags.iter().any(|f|!f.damaged));
  let mut color=Layer::new(Kind::Chroma);color.params.hue=70.;color.params.scheme=7;
  p.layers.insert(0,color);
  let before=Engine::new(&p).unwrap().frame(0.4);
  p.layers.swap(0,1);
  let after=Engine::new(&p).unwrap().frame(0.4);
  assert_ne!(before,after);
 }
}

#[cfg(test)]
mod performance_tests {
 use super::*;
 #[test]
 fn checkpoints_match_fixed_step_reference() {
  let track=Track::new(50.,35.,85.,-80.,5.,180.,0.45,0.25,220.,48.);
  let mut reference=track.states[0];
  for step in 0..=2880 {
   if step%13==0 {
    let (x,y,r)=track.at(step as f32/60.);
    assert!((x-reference.x).abs()<0.01);
    assert!((y-reference.y).abs()<0.01);
    assert!((r-reference.rot).abs()<0.01);
   }
   track.step(&mut reference);
  }
  assert!(track.states.len()<=97);
  let smoke=Track::new(30.,30.,70.,-20.,0.,-25.,0.45,0.25,220.,48.);
  assert!(smoke.states.len()<=97);
  assert!(smoke.at(48.).1.is_finite());
 }
 #[test]
 fn reused_buffers_and_backward_seek_match() {
  let mut p=Project::demo();p.width=128;p.height=96;
  let mut off=Layer::new(Kind::Destroy);off.enabled=false;p.layers.push(off);
  p.layers.push(Layer::new(Kind::Chroma));
  let e=Engine::new(&p).unwrap();assert_eq!(e.layers.len(),2);
  assert!(e.layers[1].frags.is_empty()&&e.layers[1].particles.is_empty());
  let mut out=RgbaImage::new(128,96);let mut scratch=RgbaImage::new(128,96);
  let ptr=out.as_raw().as_ptr();let scratch_ptr=scratch.as_raw().as_ptr();
  for t in [0.,1.5,0.2,3.8,0.2]{e.render_into(t,&mut out,&mut scratch);assert_eq!(out,e.frame(t));assert_eq!(ptr,out.as_raw().as_ptr());assert_eq!(scratch_ptr,scratch.as_raw().as_ptr());}
 }
 #[test]
 fn invisible_particles_do_not_allocate_tracks() {
  let mut p=Project::demo();p.layers[0].effects=false;
  let e=Engine::new(&p).unwrap();
  assert!(e.layers[0].particles.is_empty()&&e.layers[0].flows.is_empty());
 }
}

#[cfg(test)]
mod sprite_render_tests {
 use super::*;
 #[test] fn rotated_texture_has_no_sampling_holes(){
  let mut p=Project::demo();p.width=128;p.height=128;
  p.source=Sprite::from_image(RgbaImage::from_pixel(24,24,Rgba([100,130,160,255]))).unwrap();
  p.layers[0].fracture=false;
  let e=Engine::new(&p).unwrap();let f=&e.layers[0].frags[0];
  let mut out=RgbaImage::new(128,128);draw_fragment(&mut out,f,64.,64.,0.42);
  for y in 45..83{for x in 45..83{assert_eq!(out.get_pixel(x,y)[3],255,"hole at {x},{y}");}}
 }
 #[test] fn asset_atlas_has_multiple_shades_and_silhouettes(){
  for tile in TILES {assert!(tile.iter().all(|row|row.len()==tile[0].len()));assert!(tile.iter().any(|row|row.contains('0')));assert!(tile.iter().any(|row|row.contains('3')));}
  let mut im=RgbaImage::new(64,64);stamp_asset(&mut im,2,32.,32.,12.,0.3,[180,160,130],255);
  let shades:std::collections::BTreeSet<_>=im.pixels().filter(|p|p[3]>0).map(|p|p[0]).collect();assert!(shades.len()>=3);
 }
 #[test] fn streams_are_continuous_and_attached(){
  let mut p=Project::demo();p.width=192;p.height=192;
  let l=&mut p.layers[0];l.sprite=false;l.params.particles=0;l.params.liquid=1;l.params.fire=0;l.params.smoke=0;l.params.shock=0.;l.params.flow=80;l.params.stream_duration=2.;
  let e=Engine::new(&p).unwrap();let a=&e.layers[0];assert!(!a.flows.is_empty());
  let f=&a.flows[0];let t=0.25;let mut im=RgbaImage::new(192,192);
  draw_jet(&mut im,f,&a.frags[f.fragment],t,&p.layers[0].params,172.);
  let (x,y,rot)=a.frags[f.fragment].track.at(t);let (sn,cs)=rot.sin_cos();let o=a.frags[f.fragment].outlet;
  let x=(x+o[0]*cs-o[1]*sn).round() as i32;let y=(y+o[0]*sn+o[1]*cs).round() as i32;
  assert!(x>=0&&y>=0&&x<192&&y<192);
  assert_eq!(im.get_pixel(x as u32,y as u32)[3],255);
  assert!(im.pixels().filter(|p|p[3]>0).count()>12);
 }
}

#[cfg(test)]mod zone_jet_tests{
 use super::*;
 #[test]fn emission_uses_zone_specific_atlas(){
  let mut p=Project::demo();p.width=128;p.height=128;p.layers[0].params.particles=240;
  let e=Engine::new(&p).unwrap();let particles=&e.layers[0].particles;
  for zone in 1..=6{let choices:Vec<_>=particles.iter().filter(|q|q.zone==zone&&(q.tile<5||q.tile>=12)).collect();assert!(!choices.is_empty());assert!(choices.iter().all(|q|crate::particle_assets::zone_variants(zone).iter().any(|a|a.tile==q.tile)));}
  p.layers[0].targets=[false;9];p.layers[0].targets[1]=true;
  let e=Engine::new(&p).unwrap();assert!(e.layers[0].particles.iter().all(|q|q.zone==1));
 }
 #[test]fn jet_packet_is_independent_and_stops_at_floor(){
  let p=Params::default();let s=JetSample{birth:0.,x:20.,y:20.,vx:50.,vy:100.,width:2.,life:1.};
  let a=jet_pos(&s,0.2,&p,40.);let b=jet_pos(&s,0.6,&p,40.);assert_eq!(a,b);assert_eq!(a[1],40.);
  let c=jet_pos(&s,0.02,&p,40.);assert!(c[0]>20.&&c[1]>20.&&c[1]<40.);
 }
}

#[cfg(test)]mod explosion_tests{
 use super::*;
 #[test]fn object_explosion_is_separate_from_anatomy(){
  let mut p=Project::demo();p.width=160;p.height=128;p.layers=vec![Layer::new(Kind::Destroy)];
  let a=Engine::new(&p).unwrap();assert!(a.layers[0].explosion.is_some());assert!(a.layers[0].particles.is_empty());
  assert_ne!(a.frame(0.),a.frame(0.2));
  p.layers[0].sprite=false;let a=Engine::new(&p).unwrap();assert!(a.frame(0.2).pixels().any(|c|c[0]>180&&c[1]>70&&c[3]>0));
  p.layers[0].effects=false;let a=Engine::new(&p).unwrap();assert!(a.frame(0.2).pixels().all(|c|c[3]==0));
 }
 #[test]fn original_explosion_presets_valid_and_distinct(){
  let mut p=Project::demo();p.width=96;p.height=96;p.layers=vec![Layer::new(Kind::Destroy)];p.layers[0].sprite=false;
  for i in 0..17{p.layers[0].apply_preset(i);assert!(p.validate().is_ok(),"preset {i}");}
  p.layers[0].apply_preset(15);assert!(Engine::new(&p).unwrap().frame(0.2).pixels().all(|c|c[3]==0));
  p.layers[0].apply_preset(0);let fire=Engine::new(&p).unwrap().frame(0.2);
  p.layers[0].apply_preset(9);let energy=Engine::new(&p).unwrap().frame(0.2);assert_ne!(fire,energy);
 }
}
