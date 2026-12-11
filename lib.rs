//! Native helper for the Custom Ping Sunbird plugin.
//!
//! Exports follow the Sunbird native-library contract from phoenix.d.ts:
//!   int  sunbird_native_init(const SunbirdApi *api)   -> 0 on success
//!   void sunbird_native_unload(void)
//!   void <name>(const u8 *arg, usize len,
//!               void (*reply)(void *slot, const u8 *bytes, usize len), void *slot)
//!
//! This library never touches Discord's own code. It only plays a sound file when the
//! plugin asks it to, so it does not use the SunbirdApi table at all.

use std::ffi::c_void;
use std::fs::File;
use std::io::BufReader;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

type Reply = extern "C" fn(slot: *mut c_void, bytes: *const u8, len: usize);

/// Limit overlapping sounds so a message flood can't spawn unlimited audio threads.
const MAX_PLAYING: usize = 4;
static PLAYING: AtomicUsize = AtomicUsize::new(0);

#[no_mangle]
pub extern "C" fn sunbird_native_init(_api: *const c_void) -> i32 {
    0
}

#[no_mangle]
pub extern "C" fn sunbird_native_unload() {}

/// Argument format: "<volume percent>\n<absolute path to audio file>".
/// Replies "ok" once playback has started, or "error: <reason>".
///
/// # Safety
/// `arg` must point to `len` readable bytes and `reply` must be callable, as the
/// Sunbird runtime guarantees.
#[no_mangle]
pub unsafe extern "C" fn customping_play(
    arg: *const u8,
    len: usize,
    reply: Reply,
    slot: *mut c_void,
) {
    let result = if arg.is_null() {
        Err("no argument".to_string())
    } else {
        let bytes = std::slice::from_raw_parts(arg, len);
        match std::str::from_utf8(bytes) {
            Ok(s) => start(s),
            Err(_) => Err("argument is not valid UTF-8".to_string()),
        }
    };
    let msg = match result {
        Ok(()) => "ok".to_string(),
        Err(e) => format!("error: {e}"),
    };
    reply(slot, msg.as_ptr(), msg.len());
}

fn start(arg: &str) -> Result<(), String> {
    let (vol, path) = arg.split_once('\n').ok_or("expected \"volume\\npath\"")?;
    let volume = (vol.trim().parse::<f32>().map_err(|_| "bad volume")? / 100.0).clamp(0.0, 2.0);
    let path = path.trim().to_string();
    if path.is_empty() {
        return Err("no sound file set".into());
    }
    if !std::path::Path::new(&path).is_file() {
        return Err(format!("file not found: {path}"));
    }
    if PLAYING.fetch_add(1, Ordering::SeqCst) >= MAX_PLAYING {
        PLAYING.fetch_sub(1, Ordering::SeqCst);
        return Ok(()); // already busy; drop this one quietly
    }

    thread::spawn(move || {
        let _ = play_blocking(&path, volume);
        PLAYING.fetch_sub(1, Ordering::SeqCst);
    });
    Ok(())
}

fn play_blocking(path: &str, volume: f32) -> Result<(), Box<dyn std::error::Error>> {
    // The output stream is not Send, so it is created and kept on this thread.
    let (_stream, handle) = rodio::OutputStream::try_default()?;
    let sink = rodio::Sink::try_new(&handle)?;
    let source = rodio::Decoder::new(BufReader::new(File::open(path)?))?;
    sink.set_volume(volume);
    sink.append(source);
    sink.sleep_until_end();
    Ok(())
}
