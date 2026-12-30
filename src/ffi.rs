//! C ABI for embedding KDSpeak in other languages.
//!
//! Ownership:
//! - [`kdspeak_new`] returns a handle that the caller must free with [`kdspeak_free`].
//! - [`kdspeak_synthesize`] writes a WAV buffer that the caller must free with
//!   [`kdspeak_free_bytes`], passing the same pointer and length.
//! - Strings are UTF-8 and NUL-terminated. Null pointers are rejected.

use crate::engine::Tts;
use crate::wav::wav_bytes;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::ptr;
use std::slice;

/// Opaque engine handle used by the C ABI.
pub struct KdspeakHandle {
    tts: Tts,
    last_error: Option<CString>,
}

fn set_error(handle: &mut KdspeakHandle, message: impl Into<Vec<u8>>) {
    handle.last_error = CString::new(message).ok();
}

/// Load a voice. `config` is the UTF-8 JSON text. Returns null on failure.
///
/// # Safety
/// `model` must point to `model_len` readable bytes. `config` must be a valid C string.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_new(
    model: *const u8,
    model_len: usize,
    config: *const c_char,
) -> *mut KdspeakHandle {
    if model.is_null() || config.is_null() {
        return ptr::null_mut();
    }
    let bytes = slice::from_raw_parts(model, model_len).to_vec();
    let Ok(config) = CStr::from_ptr(config).to_str() else {
        return ptr::null_mut();
    };
    match Tts::new(bytes, config) {
        Ok(tts) => Box::into_raw(Box::new(KdspeakHandle {
            tts,
            last_error: None,
        })),
        Err(_) => ptr::null_mut(),
    }
}

/// Free a handle from [`kdspeak_new`]. Null is ignored.
///
/// # Safety
/// `handle` must be null or a pointer returned by [`kdspeak_new`] that has not been freed.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_free(handle: *mut KdspeakHandle) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// Last error message, or null. The pointer is valid until the next call on this handle.
///
/// # Safety
/// `handle` must be a live handle from [`kdspeak_new`].
#[no_mangle]
pub unsafe extern "C" fn kdspeak_last_error(handle: *const KdspeakHandle) -> *const c_char {
    if handle.is_null() {
        return ptr::null();
    }
    match (*handle).last_error.as_ref() {
        Some(message) => message.as_ptr(),
        None => ptr::null(),
    }
}

/// Sample rate of the loaded voice, or 0 if `handle` is null.
///
/// # Safety
/// `handle` must be null or a live handle from [`kdspeak_new`].
#[no_mangle]
pub unsafe extern "C" fn kdspeak_sample_rate(handle: *const KdspeakHandle) -> u32 {
    if handle.is_null() {
        0
    } else {
        (*handle).tts.sample_rate
    }
}

/// Set speed. 1.0 is the trained rate.
///
/// # Safety
/// `handle` must be a live handle from [`kdspeak_new`].
#[no_mangle]
pub unsafe extern "C" fn kdspeak_set_speed(handle: *mut KdspeakHandle, speed: f32) {
    if !handle.is_null() {
        (*handle).tts.speed = speed;
    }
}

/// Set volume. 1.0 is unchanged, 0.0 is silence.
///
/// # Safety
/// `handle` must be a live handle from [`kdspeak_new`].
#[no_mangle]
pub unsafe extern "C" fn kdspeak_set_volume(handle: *mut KdspeakHandle, volume: f32) {
    if !handle.is_null() {
        (*handle).tts.volume = volume;
    }
}

/// Set pitch. 1.0 is unchanged.
///
/// # Safety
/// `handle` must be a live handle from [`kdspeak_new`].
#[no_mangle]
pub unsafe extern "C" fn kdspeak_set_pitch(handle: *mut KdspeakHandle, pitch: f32) {
    if !handle.is_null() {
        (*handle).tts.pitch = pitch;
    }
}

/// Set Piper expressiveness from 0 to 1.
///
/// # Safety
/// `handle` must be a live handle from [`kdspeak_new`].
#[no_mangle]
pub unsafe extern "C" fn kdspeak_set_expressiveness(handle: *mut KdspeakHandle, value: f32) {
    if !handle.is_null() {
        (*handle).tts.expressiveness = Some(value);
    }
}

/// Turn Singlish reading on (`on != 0`) or off.
///
/// # Safety
/// `handle` must be a live handle from [`kdspeak_new`].
#[no_mangle]
pub unsafe extern "C" fn kdspeak_set_singlish(handle: *mut KdspeakHandle, on: i32) {
    if !handle.is_null() {
        (*handle).tts.set_singlish(on != 0);
    }
}

/// Spell leftover unknown Latin words when `on != 0`.
///
/// # Safety
/// `handle` must be a live handle from [`kdspeak_new`].
#[no_mangle]
pub unsafe extern "C" fn kdspeak_set_spell_unknown(handle: *mut KdspeakHandle, on: i32) {
    if !handle.is_null() {
        (*handle).tts.set_spell_unknown(on != 0);
    }
}

/// Teach a pronunciation. Returns 0 on success and -1 on failure.
///
/// # Safety
/// All pointers must be valid C strings, and `handle` a live handle.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_add_word(
    handle: *mut KdspeakHandle,
    word: *const c_char,
    sinhala: *const c_char,
) -> i32 {
    if handle.is_null() || word.is_null() || sinhala.is_null() {
        return -1;
    }
    let (Ok(word), Ok(sinhala)) = (
        CStr::from_ptr(word).to_str(),
        CStr::from_ptr(sinhala).to_str(),
    ) else {
        set_error(&mut *handle, "word and spelling must be UTF-8");
        return -1;
    };
    (*handle).tts.add_word(word, sinhala);
    0
}

/// Drop a taught pronunciation. Returns 0 on success and -1 on failure.
///
/// # Safety
/// `handle` must be live and `word` a valid C string.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_remove_word(
    handle: *mut KdspeakHandle,
    word: *const c_char,
) -> i32 {
    if handle.is_null() || word.is_null() {
        return -1;
    }
    let Ok(word) = CStr::from_ptr(word).to_str() else {
        set_error(&mut *handle, "word must be UTF-8");
        return -1;
    };
    (*handle).tts.remove_word(word);
    0
}

/// Load a JSON object of word to Sinhala spelling. Returns 0 on success.
///
/// # Safety
/// `handle` must be live and `json` a valid C string.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_load_lexicon(
    handle: *mut KdspeakHandle,
    json: *const c_char,
) -> i32 {
    load_json(handle, json, true)
}

/// Pin IPA phonemes for a word. Returns 0 on success and -1 on failure.
///
/// # Safety
/// All pointers must be valid C strings, and `handle` a live handle.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_add_phonemes(
    handle: *mut KdspeakHandle,
    word: *const c_char,
    ipa: *const c_char,
) -> i32 {
    if handle.is_null() || word.is_null() || ipa.is_null() {
        return -1;
    }
    let (Ok(word), Ok(ipa)) = (CStr::from_ptr(word).to_str(), CStr::from_ptr(ipa).to_str()) else {
        set_error(&mut *handle, "word and IPA must be UTF-8");
        return -1;
    };
    (*handle).tts.add_phonemes(word, ipa);
    0
}

/// Load a JSON object of word to IPA. Returns 0 on success.
///
/// # Safety
/// `handle` must be live and `json` a valid C string.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_load_phonemes(
    handle: *mut KdspeakHandle,
    json: *const c_char,
) -> i32 {
    load_json(handle, json, false)
}

unsafe fn load_json(handle: *mut KdspeakHandle, json: *const c_char, lexicon: bool) -> i32 {
    if handle.is_null() || json.is_null() {
        return -1;
    }
    let Ok(json) = CStr::from_ptr(json).to_str() else {
        set_error(&mut *handle, "JSON must be UTF-8");
        return -1;
    };
    let result = if lexicon {
        (*handle).tts.normalizer.load_lexicon_json(json)
    } else {
        (*handle).tts.normalizer.load_phonemes_json(json)
    };
    match result {
        Ok(_) => 0,
        Err(message) => {
            set_error(&mut *handle, message);
            -1
        }
    }
}

/// Phoneme lines for `text`, joined by newlines. Free with [`kdspeak_free_string`].
/// Returns null on failure.
///
/// # Safety
/// `handle` must be live and `text` a valid C string.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_phonemes(
    handle: *mut KdspeakHandle,
    text: *const c_char,
) -> *mut c_char {
    text_query(handle, text, true)
}

/// Skipped Latin words, joined by newlines. Free with [`kdspeak_free_string`].
///
/// # Safety
/// `handle` must be live and `text` a valid C string.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_skipped_words(
    handle: *mut KdspeakHandle,
    text: *const c_char,
) -> *mut c_char {
    text_query(handle, text, false)
}

unsafe fn text_query(
    handle: *mut KdspeakHandle,
    text: *const c_char,
    phonemes: bool,
) -> *mut c_char {
    if handle.is_null() || text.is_null() {
        return ptr::null_mut();
    }
    let Ok(text) = CStr::from_ptr(text).to_str() else {
        set_error(&mut *handle, "text must be UTF-8");
        return ptr::null_mut();
    };
    let (plan, skipped) = (*handle).tts.plan(text);
    let body = if phonemes {
        plan.iter()
            .map(|sentence| (*handle).tts.ipa(sentence))
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        skipped.join("\n")
    };
    match CString::new(body) {
        Ok(value) => value.into_raw(),
        Err(_) => {
            set_error(&mut *handle, "result contained a NUL byte");
            ptr::null_mut()
        }
    }
}

/// Free a string from [`kdspeak_phonemes`] or [`kdspeak_skipped_words`].
///
/// # Safety
/// `text` must be null or a pointer returned by those functions.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_free_string(text: *mut c_char) {
    if !text.is_null() {
        drop(CString::from_raw(text));
    }
}

/// Synthesize `text` to a WAV buffer. Returns 0 on success and -1 on failure.
/// On success, `*wav` and `*wav_len` are set; free them with [`kdspeak_free_bytes`].
///
/// # Safety
/// `handle` must be live. `text` must be a C string. `wav` and `wav_len` must be writable.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_synthesize(
    handle: *mut KdspeakHandle,
    text: *const c_char,
    wav: *mut *mut u8,
    wav_len: *mut usize,
) -> i32 {
    if handle.is_null() || text.is_null() || wav.is_null() || wav_len.is_null() {
        return -1;
    }
    *wav = ptr::null_mut();
    *wav_len = 0;
    let Ok(text) = CStr::from_ptr(text).to_str() else {
        set_error(&mut *handle, "text must be UTF-8");
        return -1;
    };
    match (*handle).tts.synthesize(text) {
        Ok(audio) => {
            let mut bytes = wav_bytes((*handle).tts.sample_rate, &audio).into_boxed_slice();
            *wav_len = bytes.len();
            *wav = bytes.as_mut_ptr();
            std::mem::forget(bytes);
            (*handle).last_error = None;
            0
        }
        Err(message) => {
            set_error(&mut *handle, message);
            -1
        }
    }
}

/// Free a WAV buffer from [`kdspeak_synthesize`].
///
/// # Safety
/// `wav` and `wav_len` must be the values produced by a successful [`kdspeak_synthesize`] call.
#[no_mangle]
pub unsafe extern "C" fn kdspeak_free_bytes(wav: *mut u8, wav_len: usize) {
    if !wav.is_null() {
        drop(Box::from_raw(ptr::slice_from_raw_parts_mut(wav, wav_len)));
    }
}
