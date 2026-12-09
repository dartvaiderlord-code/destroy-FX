pub enum Event { Loaded(i32,Vec<u8>), Status(String) }
#[cfg(not(target_os="android"))]
mod imp {
 use super::Event;
 pub fn open(kind:i32)->Result<Option<Event>,String>{let dialog=rfd::FileDialog::new();let dialog=if kind==-2||kind==-3{dialog.add_filter("Проект", &["json"])}else{dialog.add_filter("Изображения",&["png","jpg","jpeg","webp","gif"])};if let Some(path)=dialog.pick_file(){let n=std::fs::metadata(&path).map_err(|e|e.to_string())?.len();if n>24_000_000{return Err("Файл слишком большой".into())}Ok(Some(Event::Loaded(kind,std::fs::read(path).map_err(|e|e.to_string())?)))}else{Ok(None)}}
 pub fn save(name:&str,mime:&str,data:Vec<u8>)->Result<(),String>{let ext=match mime{"image/gif"=>"gif","application/json"=>"json",_=>"png"};if let Some(path)=rfd::FileDialog::new().set_file_name(name).add_filter(ext,&[ext]).save_file(){std::fs::write(path,data).map_err(|e|e.to_string())?;}Ok(())}
 pub fn poll()->Option<Event>{None}
}
#[cfg(target_os="android")]
mod imp {
 use super::Event;
 use android_activity::AndroidApp;
 use jni::{JNIEnv,JavaVM,objects::{JClass,JObject,JValue,JByteArray,JString}};
 use std::sync::{Mutex,OnceLock};
 static APP:OnceLock<AndroidApp>=OnceLock::new();
 static QUEUE:Mutex<Vec<Event>>=Mutex::new(Vec::new());
 static REPAINT:OnceLock<eframe::egui::Context>=OnceLock::new();
 pub fn set_repaint(ctx:eframe::egui::Context){let _=REPAINT.set(ctx);}
 fn wake(){if let Some(ctx)=REPAINT.get(){ctx.request_repaint();}}
 pub fn init(app:AndroidApp){let _=APP.set(app);}
 fn with_activity<T>(f:impl FnOnce(&mut JNIEnv<'_>, &JObject<'_>)->jni::errors::Result<T>)->Result<T,String>{
  let app=APP.get().ok_or("Android activity not ready")?;
  let vm=unsafe{JavaVM::from_raw(app.vm_as_ptr().cast())}.map_err(|e|e.to_string())?;
  let mut env=vm.attach_current_thread().map_err(|e|e.to_string())?;
  let activity=unsafe{JObject::from_raw(app.activity_as_ptr().cast())};
  let result=f(&mut env,&activity);
  if env.exception_check().unwrap_or(false){let _=env.exception_clear();return Err("Ошибка системного диалога Android".into())}
  result.map_err(|e|e.to_string())
 }
 pub fn open(kind:i32)->Result<Option<Event>,String>{with_activity(|env,a|{env.call_method(a,"pickFile","(I)V",&[JValue::Int(kind)])?;Ok(())})?;Ok(None)}
 pub fn save(name:&str,mime:&str,data:Vec<u8>)->Result<(),String>{with_activity(|env,a|{let name=JObject::from(env.new_string(name)?);let mime=JObject::from(env.new_string(mime)?);let bytes=JObject::from(env.byte_array_from_slice(&data)?);env.call_method(a,"saveFile","(Ljava/lang/String;Ljava/lang/String;[B)V",&[JValue::Object(&name),JValue::Object(&mime),JValue::Object(&bytes)])?;Ok(())})}
 pub fn poll()->Option<Event>{let mut q=QUEUE.lock().ok()?;if q.is_empty(){None}else{Some(q.remove(0))}}
 #[no_mangle]pub extern "system" fn Java_org_destroyfx_nativeapp_MainActivity_nativeLoaded(env:JNIEnv,_:JClass,kind:i32,bytes:JByteArray){if let Ok(bytes)=env.convert_byte_array(bytes){if let Ok(mut q)=QUEUE.lock(){q.push(Event::Loaded(kind,bytes));wake();}}}
 #[no_mangle]pub extern "system" fn Java_org_destroyfx_nativeapp_MainActivity_nativeStatus(mut env:JNIEnv,_:JClass,msg:JString){if let Ok(msg)=env.get_string(&msg){if let Ok(mut q)=QUEUE.lock(){q.push(Event::Status(msg.into()));wake();}}}
}
pub use imp::*;
