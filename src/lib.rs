use std::ptr;
use libc::{c_void, c_int, c_float, size_t};

// Embed the model directly into the library binary
const MODEL_BYTES: &[u8] = include_bytes!("../models/ten-vad.onnx");

unsafe extern "C" {
    fn ten_vad_create(handle: *mut *mut c_void, hop_size: usize, threshold: c_float, model_data: *const c_void, model_size: size_t) -> c_int;
    fn ten_vad_process(
        handle: *mut c_void,
        audio_data: *const i16,
        audio_data_length: usize,
        out_probability: *mut c_float,
        out_flag: *mut c_int,
    ) -> c_int;
    fn ten_vad_destroy(handle: *mut *mut c_void) -> c_int;
}

pub struct TenVad {
    handle: *mut c_void,
    hop_size: usize,
}

unsafe impl Send for TenVad {}

impl TenVad {
    /// Creates a new Voice Activity Detector instance.
    /// The ONNX model is embedded in the library, so no path is needed.
    pub fn new(hop_size: usize, threshold: f32) -> Result<Self, String> {
        let mut handle: *mut c_void = ptr::null_mut();
        
        unsafe {
            if ten_vad_create(
                &mut handle, 
                hop_size, 
                threshold, 
                MODEL_BYTES.as_ptr() as *const c_void, 
                MODEL_BYTES.len()
            ) != 0 {
                return Err("Failed to create TenVad instance (embedded model init failed)".to_string());
            }
        }
        
        Ok(TenVad { handle, hop_size })
    }

    pub fn process(&mut self, audio_data: &[i16]) -> Result<(f32, bool), String> {
        if audio_data.len() != self.hop_size {
            return Err(format!("Audio data length {} must match hop size {}", audio_data.len(), self.hop_size));
        }

        let mut out_prob: f32 = 0.0;
        let mut out_flag: i32 = 0;

        unsafe {
            if ten_vad_process(self.handle, audio_data.as_ptr(), audio_data.len(), &mut out_prob, &mut out_flag) != 0 {
                return Err("Failed to process audio frame".to_string());
            }
        }

        Ok((out_prob, out_flag != 0))
    }
}

impl Drop for TenVad {
    fn drop(&mut self) {
        unsafe {
            ten_vad_destroy(&mut self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_process() {
        let hop_size = 256;
        let vad_result = TenVad::new(hop_size, 0.5);
        assert!(vad_result.is_ok(), "Failed to create TenVad instance: {:?}", vad_result.err());
        let mut vad = vad_result.unwrap();

        let audio_frame = vec![0i16; hop_size];
        let process_result = vad.process(&audio_frame);
        assert!(process_result.is_ok(), "Failed to process audio frame: {:?}", process_result.err());
        let (prob, flag) = process_result.unwrap();
        println!("Probability: {}, Flag: {}", prob, flag);
        assert!(prob >= 0.0 && prob <= 1.0);
    }
}