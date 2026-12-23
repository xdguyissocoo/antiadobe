use crate::engine::CreativeEngine;
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jlong, jstring, JNIEnv as RawJNIEnv};
use jni::JNIEnv;
use serde_json::Value;
use std::ffi::CStr;
use std::os::raw::c_char;
use std::panic;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

static ENGINE_LOCK: RwLock<()> = RwLock::new(());

fn read_lock() -> RwLockReadGuard<'static, ()> {
    ENGINE_LOCK.read().unwrap_or_else(|e| e.into_inner())
}

fn write_lock() -> RwLockWriteGuard<'static, ()> {
    ENGINE_LOCK.write().unwrap_or_else(|e| e.into_inner())
}

fn catch<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
    R: Default,
{
    match panic::catch_unwind(panic::AssertUnwindSafe(f)) {
        Ok(v) => v,
        Err(_) => R::default(),
    }
}

fn to_string(env: &mut JNIEnv, s: JString) -> String {
    if s.is_null() {
        return String::new();
    }
    unsafe {
        let raw: *mut RawJNIEnv = env.get_raw();
        let get = match (**raw).GetStringUTFChars {
            Some(f) => f,
            None => return String::new(),
        };
        let release = match (**raw).ReleaseStringUTFChars {
            Some(f) => f,
            None => return String::new(),
        };
        let ptr = get(raw, s.as_raw(), std::ptr::null_mut());
        if ptr.is_null() {
            return String::new();
        }
        let bytes = CStr::from_ptr(ptr).to_bytes();
        let out = if bytes.is_ascii() {
            String::from_utf8_lossy(bytes).into_owned()
        } else {
            cesu8::from_java_cesu8(bytes)
                .map(|c| c.into_owned())
                .unwrap_or_else(|_| String::from_utf8_lossy(bytes).into_owned())
        };
        release(raw, s.as_raw(), ptr);
        out
    }
}

fn ret_string(env: &mut JNIEnv, s: &str) -> jstring {
    unsafe {
        let raw: *mut RawJNIEnv = env.get_raw();
        let new_string = match (**raw).NewStringUTF {
            Some(f) => f,
            None => return std::ptr::null_mut(),
        };
        let mut bytes = if s.is_ascii() {
            s.as_bytes().to_vec()
        } else {
            cesu8::to_java_cesu8(s).into_owned()
        };
        bytes.push(0);
        new_string(raw, bytes.as_ptr() as *const c_char)
    }
}

fn ret_opt_string(env: &mut JNIEnv, s: Option<&str>) -> jstring {
    match s {
        Some(v) => ret_string(env, v),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_antiadobe_app_Core_nativeCreate(
    mut env: JNIEnv,
    _: JClass,
    data_dir: JString,
) -> jlong {
    let _guard = write_lock();
    catch(|| {
        let dir = to_string(&mut env, data_dir);
        let e = Box::new(CreativeEngine::new(&dir));
        Box::into_raw(e) as jlong
    })
}

#[no_mangle]
pub extern "system" fn Java_com_antiadobe_app_Core_nativeDestroy(_: JNIEnv, _: JClass, handle: jlong) {
    let _guard = write_lock();
    if handle != 0 {
        catch(|| {
            drop(unsafe { Box::from_raw(handle as *mut CreativeEngine) });
        });
    }
}

#[no_mangle]
pub extern "system" fn Java_com_antiadobe_app_Core_nativeGetSettings(
    mut env: JNIEnv,
    _: JClass,
    handle: jlong,
) -> jstring {
    let _guard = read_lock();
    catch(|| match engine_ref(handle) {
        Some(e) => ret_string(&mut env, &serde_json::to_string(&e.settings).unwrap_or_else(|_| "{}".into())),
        None => std::ptr::null_mut(),
    })
}

#[no_mangle]
pub extern "system" fn Java_com_antiadobe_app_Core_nativeUpdateSetting(
    mut env: JNIEnv,
    _: JClass,
    handle: jlong,
    key: JString,
    value_json: JString,
) -> jboolean {
    let _guard = write_lock();
    catch(|| match engine_mut(handle) {
        Some(e) => {
            let k = to_string(&mut env, key);
            let v = to_string(&mut env, value_json);
            let parsed: Value = serde_json::from_str(&v).unwrap_or(Value::String(v.clone()));
            if e.update_setting(&k, &parsed) { 1 } else { 0 }
        }
        None => 0,
    })
}

#[no_mangle]
pub extern "system" fn Java_com_antiadobe_app_Core_nativeResetSettings(
    _: JNIEnv,
    _: JClass,
    handle: jlong,
) {
    let _guard = write_lock();
    if let Some(e) = engine_mut(handle) {
        catch(|| e.settings = serde_json::from_value(serde_json::json!({
            "theme": "light",
            "grid_snap": true,
            "keyboard_shortcuts": true,
            "last_used_tool": "select",
            "version": "1.0.0"
        })).unwrap_or_default());
    }
}

#[no_mangle]
pub extern "system" fn Java_com_antiadobe_app_Core_nativeResolveTool(
    mut env: JNIEnv,
    _: JClass,
    handle: jlong,
    input: JString,
) -> jstring {
    let _guard = read_lock();
    catch(|| match engine_ref(handle) {
        Some(e) => {
            let inp = to_string(&mut env, input);
            ret_string(&mut env, &e.resolve_tool(&inp))
        }
        None => ret_string(&mut env, ""),
    })
}

fn engine_ref(handle: jlong) -> Option<&'static CreativeEngine> {
    if handle == 0 {
        return None;
    }
    unsafe { Some(&*(handle as *const CreativeEngine)) }
}

fn engine_mut(handle: jlong) -> Option<&'mut mut CreativeEngine> {
    if handle == 0 {
        return None;
    }
    unsafe { Some(&mut *(handle as *mut CreativeEngine)) }
}