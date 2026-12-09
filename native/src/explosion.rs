//! Separate object-explosion renderer, adapted from the original Image Destroyer
//! cloud and flash equations. All textures generated once per prepared layer.
use image::{Rgba,RgbaImage};
use crate::engine::{Params,Rng,blend,put};
const TAU:f32=std::f32::consts::TAU;
const N:u32=48;
#[derive(Clone,serde::Serialize,serde::Deserialize)]
#[serde(default)]
pub struct Blast {
 pub fire:f32,pub smoke:f32,pub sparks:f32,pub burn:f32,pub dust:f32,pub energy:f32,
 pub cloud_size:f32,pub cloud_detail:f32,pub buoyancy:f32,pub flash:f32,pub trails:f32,pub contrast:f32,
 pub life:f32,pub char_amount:f32,pub debris:f32,pub radius:f32,pub lift:f32,pub propagation:f32,
 pub pattern:u8,pub direction:u8,pub floor:bool,pub fade:bool,
}
impl Default for Blast{fn default()->Self{Self{fire:1.,smoke:0.8,sparks:0.6,burn:1.,dust:0.,energy:0.,cloud_size:1.,cloud_detail:1.,buoyancy:1.,flash:1.,trails:1.,contrast:1.,life:1.,char_amount:0.6,debris:1.,radius:0.34,lift:0.6,propagation:0.18,pattern:0,direction:0,floor:false,fade:true}}}
impl Blast{
 pub fn valid(&self)->bool{[self.fire,self.smoke,self.sparks,self.burn,self.dust,self.energy,self.buoyancy,self.flash,self.trails,self.contrast].iter().all(|v|(0.0..=2.).contains(v))&&(0.3..=1.8).contains(&self.cloud_size)&&(0.3..=1.6).contains(&self.cloud_detail)&&(0.2..=2.).contains(&self.life)&&(0.0..=1.).contains(&self.char_amount)&&(0.0..=1.).contains(&self.debris)&&(0.12..=0.8).contains(&self.radius)&&(0.0..=1.5).contains(&self.lift)&&(0.0..=1.5).contains(&self.propagation)&&self.pattern<=3&&self.direction<=4}
 pub fn preset(i:usize)->Params{
  let mut p=Params::default();p.duration=2.5;p.delay=0.;p.chunks=90;p.power=120.;p.gravity=185.;p.drag=0.5;p.spin=8.;p.bounce=0.22;p.edge_depth=0;p.liquid=0;p.flow=0;p.particles=0;p.fire=0;p.smoke=0;p.shock=0.65;p.seed=42;p.color=[158,21,40];
  let b=&mut p.blast;
  match i {
   0=>{},
   1=>{b.fire=1.6;b.smoke=1.4;b.sparks=1.;b.burn=1.5;p.shock=1.;p.power=150.;},
   2=>{b.fire=0.;b.smoke=0.;b.sparks=0.;b.burn=0.;p.shock=0.;p.liquid=140;p.flow=60;b.floor=true;p.gravity=300.;},
   3=>{b.fire=0.;b.smoke=0.;b.sparks=0.45;b.burn=0.;p.shock=0.3;p.chunks=150;p.gravity=210.;},
   4=>{b.fire=0.3;b.smoke=0.45;b.sparks=1.7;b.burn=0.2;p.shock=0.5;p.chunks=70;},
   5=>{b.fire=0.;b.smoke=1.4;b.dust=1.7;b.sparks=0.;b.burn=0.;p.shock=0.4;p.gravity=390.;},
   6=>{b.pattern=1;b.fire=0.7;b.smoke=0.7;b.sparks=0.3;b.burn=1.3;b.dust=0.8;},
   7=>{b.pattern=1;p.gravity=65.;p.spin=18.;b.fire=0.7;b.smoke=0.6;b.burn=1.3;},
   8=>{b.pattern=2;p.liquid=160;p.color=[66,186,245];b.fire=0.;b.smoke=0.;b.sparks=0.;b.burn=0.;p.shock=0.2;p.chunks=150;},
   9=>{b.energy=1.8;b.sparks=1.2;b.fire=0.;b.smoke=0.3;b.burn=0.;p.shock=0.8;},
   10=>{b.energy=0.4;b.dust=0.6;b.fire=0.;b.smoke=0.2;b.sparks=0.3;b.burn=0.;p.shock=0.7;},
   11=>{b.pattern=3;p.pixel=6;p.chunks=100;b.fire=0.6;b.smoke=0.3;b.sparks=0.8;b.burn=0.4;p.shock=0.6;},
   12=>{b.pattern=2;p.chunks=240;b.fire=0.;b.smoke=0.8;b.dust=1.5;b.sparks=0.;b.burn=0.;p.gravity=52.;},
   13=>{b.fire=0.;b.smoke=0.3;b.sparks=0.;b.burn=0.;p.shock=1.8;b.dust=0.8;p.power=180.;},
   14=>{b.propagation=0.9;b.smoke=1.;b.burn=0.8;p.shock=1.;p.power=132.;},
   15=>{b.fire=0.;b.smoke=0.;b.sparks=0.;b.burn=0.;p.shock=0.;},
   16=>{p.chunks=131;p.power=186.;p.gravity=400.;p.drag=0.;p.pixel=8;b.radius=0.8;b.propagation=0.;b.fire=1.55;b.smoke=0.;b.sparks=0.6;b.burn=0.;b.cloud_size=1.5;b.buoyancy=1.5;b.fade=false;},
   _=>{}
  }p
 }
}
struct Puff{angle:f32,distance:f32,jitter:f32,scale:f32,rot:f32,drift:f32,variant:usize}
struct Mote{angle:f32,speed:f32,birth:f32,life:f32,size:f32}
pub struct Explosion{fire:Vec<Puff>,smoke:Vec<Puff>,motes:Vec<Mote>,hot:Vec<RgbaImage>,cool:Vec<RgbaImage>}
fn hash(x:i32,y:i32,seed:u64)->f32{let mut n=(x as u64).wrapping_add(seed.wrapping_mul(37)).wrapping_mul(374761393).wrapping_add((y as u64).wrapping_add(seed.wrapping_mul(13)).wrapping_mul(668265263)) as u32;n=(n^(n>>15)).wrapping_mul(1274126177);(n^(n>>16)) as f32/u32::MAX as f32}
fn mix(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
fn noise(x:f32,y:f32,seed:u64)->f32{let i=x.floor() as i32;let j=y.floor() as i32;let a=x-x.floor();let b=y-y.floor();let a=a*a*(3.-2.*a);let b=b*b*(3.-2.*b);mix(mix(hash(i,j,seed),hash(i+1,j,seed),a),mix(hash(i,j+1,seed),hash(i+1,j+1,seed),a),b)}
fn cloud(seed:u64,stage:usize,smoke:bool,contrast:f32)->RgbaImage{
 let pal=[[255.,251.,210.],[255.,215.,92.],[255.,128.,29.],[178.,53.,16.],[67.,39.,34.],[35.,33.,37.],[91.,86.,84.]];
 let cool=stage as f32/7.;let mut im=RgbaImage::new(N,N);
 for y in 0..N{for x in 0..N{let xx=(x as f32-(N as f32-1.)*0.5)/(N as f32*0.45);let yy=(y as f32-(N as f32-1.)*0.5)/(N as f32*0.45);let rad=xx.hypot(yy);
 let n=noise(xx*3.+8.,yy*3.+8.,seed)*0.60+noise(xx*7.+19.,yy*7.+19.,seed.wrapping_add(17))*0.27+noise(xx*15.,yy*15.,seed.wrapping_add(71))*0.13;
 let alpha=((1.-rad+(n-0.48)*0.62)*6.).clamp(0.,1.);if alpha==0.{continue}
 let light=(0.52+(n-0.45)*1.65-yy*0.2-xx*0.12).clamp(0.,1.);
 let col=if smoke{let a=(27.+light*(42.+contrast*31.)+cool*13.).clamp(15.,150.);[a*1.05,a,a*0.99]}else{let t=(cool*5.8+(1.-light)*1.85+rad*0.5).clamp(0.,5.999);let k=t.floor() as usize;std::array::from_fn(|i|mix(pal[k][i],pal[k+1][i],t-k as f32))};
 im.put_pixel(x,y,Rgba([col[0] as u8,col[1] as u8,col[2] as u8,(alpha*255.) as u8]));
 }}im
}
fn stamp(im:&mut RgbaImage,tex:&RgbaImage,x:f32,y:f32,r:f32,rot:f32,opacity:f32){
 if opacity<=0.||r<0.5{return}let(sn,cs)=rot.sin_cos();let w=im.width() as i32;let h=im.height() as i32;let rr=r*1.42;
 for yy in ((y-rr).floor() as i32).max(0)..=((y+rr).ceil() as i32).min(h-1){for xx in ((x-rr).floor() as i32).max(0)..=((x+rr).ceil() as i32).min(w-1){
 let dx=(xx as f32-x)/r;let dy=(yy as f32-y)/r;let u=((dx*cs+dy*sn+1.)*0.5*N as f32).floor() as i32;let v=((-dx*sn+dy*cs+1.)*0.5*N as f32).floor() as i32;
 if u>=0&&v>=0&&u<N as i32&&v<N as i32{let c=*tex.get_pixel(u as u32,v as u32);if c[3]>0{blend(im.get_pixel_mut(xx as u32,yy as u32),c,opacity);}}
 }}
}
fn line(im:&mut RgbaImage,a:[f32;2],b:[f32;2],width:f32,c:Rgba<u8>){let n=(b[0]-a[0]).hypot(b[1]-a[1]).ceil().clamp(1.,1024.) as usize;let r=(width*0.5).floor() as i32;for i in 0..=n{let t=i as f32/n as f32;let x=mix(a[0],b[0],t).round() as i32;let y=mix(a[1],b[1],t).round() as i32;for dy in -r..=r{for dx in -r..=r{put(im,x+dx,y+dy,c);}}}}
impl Explosion{
 pub fn new(p:&Params)->Self{let b=&p.blast;let mut r=Rng(p.seed.wrapping_add(1543));let mut puffs=|count:usize| (0..count).map(|i|Puff{angle:r.f()*TAU,distance:r.f(),jitter:r.f(),scale:r.f(),rot:r.f()*TAU,drift:(r.f()-0.5)*0.5,variant:i%6}).collect::<Vec<_>>();let fire=puffs((25.*b.cloud_detail*b.fire.min(1.7)).round() as usize);let smoke=puffs((28.*b.cloud_detail*b.smoke.min(1.7)).round() as usize);let motes=(0..200).map(|_|Mote{angle:r.f()*TAU,speed:0.3+r.f()*0.9,birth:r.f(),life:r.f(),size:r.f()}).collect();let mut hot=Vec::new();let mut cool=Vec::new();for i in 0..6{for stage in 0..8{if b.fire>0.||b.burn>0.{hot.push(cloud(p.seed.wrapping_add(i),stage,false,b.contrast));}if b.smoke>0.||b.dust>0.||b.burn>0.{cool.push(cloud(p.seed.wrapping_add(i+7331),stage,true,b.contrast));}}}Self{fire,smoke,motes,hot,cool}}
 fn clouds(&self,im:&mut RgbaImage,t:f32,p:&Params,smoke:bool){let b=&p.blast;let u=im.width().min(im.height()) as f32;let cx=im.width() as f32*p.origin[0];let cy=im.height() as f32*p.origin[1];let (puffs,tex,strength)=if smoke{(&self.smoke,&self.cool,b.smoke)}else{(&self.fire,&self.hot,b.fire)};if tex.is_empty(){return}
 for z in puffs{let birth=(if smoke{0.09+z.jitter*0.4}else{z.jitter*0.095})*b.life;let age=t-birth;let life=(if smoke{1.45+z.scale*1.65}else{0.42+z.scale*0.52})*b.life;if age<=0.||age>=life{continue}let q=age/life;let expand=1.-(-q*(if smoke{3.}else{6.})).exp();let spread=u*(if smoke{0.16}else{0.23})*b.cloud_size*(0.2+z.distance*0.8)*expand*(p.power/120.).sqrt().max(0.45);let x=cx+z.angle.cos()*spread+z.drift*u*0.16*q;let y=cy+z.angle.sin()*spread-u*(if smoke{0.28}else{0.08})*q*b.buoyancy;let size=u*(if smoke{0.08}else{0.095})*b.cloud_size*(0.60+z.scale*0.8)*(0.32+expand*1.12+q*0.26);let alpha=(q*(if smoke{9.}else{18.})).min(1.)*(1.-q).powf(if smoke{1.15}else{0.55})*strength.min(1.);stamp(im,&tex[z.variant*8+((q*8.) as usize).min(7)],x,y,size,z.rot+q*z.drift,alpha);}
 }
 pub fn behind(&self,im:&mut RgbaImage,t:f32,p:&Params){self.clouds(im,t,p,true);let u=im.width().min(im.height()) as f32;let x=im.width() as f32*p.origin[0];let y=im.height() as f32*p.origin[1];for j in 0..2{let q=(t-j as f32*0.12)/(0.5*p.blast.life);if q<=0.||q>=1.||p.shock<=0.{continue}let r=u*(0.03+q*0.7)*(0.7+p.shock*0.25);let n=(r*TAU).ceil().max(12.) as usize;let a=(p.shock*(1.-q).powi(2)*102.).clamp(0.,255.) as u8;for i in 0..n{let ang=i as f32/n as f32*TAU;put(im,(x+ang.cos()*r).round() as i32,(y+ang.sin()*r).round() as i32,Rgba([255,225,180,a]));}}}
 pub fn burning(&self,im:&mut RgbaImage,x:f32,y:f32,t:f32,size:f32,p:&Params,seed:usize){if self.hot.is_empty()||p.blast.burn<=0.||t<=0.||t>=1.9*p.blast.life{return}let stage=((t*4.) as usize).min(7);let a=(1.-t/(1.9*p.blast.life))*p.blast.burn.min(1.);stamp(im,&self.hot[(seed%6)*8+stage],x,y,size.max(1.),0.,a*0.82);}
 pub fn front(&self,im:&mut RgbaImage,t:f32,p:&Params){let b=&p.blast;self.clouds(im,t,p,false);let u=im.width().min(im.height()) as f32;let cx=im.width() as f32*p.origin[0];let cy=im.height() as f32*p.origin[1];
 for (kind,strength,count) in [(0,b.sparks,95),(1,b.dust,65),(2,b.energy,70)]{for (i,z) in self.motes.iter().take((count as f32*strength).round() as usize).enumerate(){let age=t-z.birth*0.15;let life=(0.3+z.life*0.7)*b.life*(if kind==1{1.7}else{1.});if age<=0.||age>=life{continue}let q=age/life;let alpha=((q*14.).min(1.)*(1.-q)*255.) as u8;let v=u*z.speed*(if kind==0{0.8}else{0.32})*(p.power/120.);let x=cx+z.angle.cos()*v*age;let y=cy+z.angle.sin()*v*age+if kind==2{0.}else{p.gravity*0.3*age*age};if kind==0{let tail=u*0.065*(1.-q)*b.trails;line(im,[x,y],[x-z.angle.cos()*tail,y-z.angle.sin()*tail],(u*0.004).max(1.),Rgba([255,(140.+100.*z.size) as u8,55,alpha]));}else if kind==1{if !self.cool.is_empty(){stamp(im,&self.cool[(i%6)*8+((q*8.) as usize).min(7)],x,y,u*(0.01+z.size*0.05)*(1.+q),z.angle,alpha as f32/255.*0.35);}}else{let mid=[x+(z.angle+1.).cos()*u*0.025,y+(z.angle+1.).sin()*u*0.025];let c=Rgba([99,201,255,alpha]);line(im,[x,y],mid,1.,c);line(im,mid,[x+z.angle.cos()*u*0.06,y+z.angle.sin()*u*0.06],1.,c);}}}
 let q=t/(0.14*b.life);if b.fire>0.&&b.flash>0.&&q>=0.&&q<1.{let radius=u*(0.045+q*0.19)*b.cloud_size;let a=((1.-q).powi(2)*b.flash*b.fire).min(1.);for y in ((cy-radius).floor() as i32).max(0)..=((cy+radius).ceil() as i32).min(im.height() as i32-1){for x in ((cx-radius).floor() as i32).max(0)..=((cx+radius).ceil() as i32).min(im.width() as i32-1){let d=(x as f32-cx).hypot(y as f32-cy)/radius;if d<1.{let color=if d<0.3{[255,255,221]}else if d<0.62{[255,208,87]}else{[255,110,25]};put(im,x,y,Rgba([color[0],color[1],color[2],((1.-d)*a*255.) as u8]));}}}}
 }
}
