//! Brings the weights of a model into memory. The wrapper has a function for it
//! as well, but no setter for `use_extra_bufts`.

use std::ffi::{CString, c_void};
use std::mem;
use std::path::Path;
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicBool, Ordering};

use llama_cpp_2::LlamaModelLoadError;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_sys_2 as sys;

use crate::LoadOptions;

/// Metal computes wrong numbers in the iOS simulator and reports no error.
const GPU_WORKS: bool = !cfg!(target_abi = "sim");

/// Ends with [`LlamaModelLoadError::NullResult`] soon after `cancel` was raised.
pub fn load(
    _: &LlamaBackend,
    path: &Path,
    options: &LoadOptions,
    cancel: &AtomicBool,
) -> Result<LlamaModel, LlamaModelLoadError> {
    let Some(name) = path.to_str() else {
        return Err(LlamaModelLoadError::PathToStrError(path.to_owned()));
    };
    let name = CString::new(name)?;

    // SAFETY: it only fills in a struct.
    let mut params = unsafe { sys::llama_model_default_params() };
    let mut no_devices = [ptr::null_mut()];
    if !(options.gpu && GPU_WORKS) {
        // Zero layers alone would leave the GPU in use for large matrices.
        params.devices = no_devices.as_mut_ptr();
        params.n_gpu_layers = 0;
    }
    params.use_extra_bufts = options.repack;
    params.progress_callback = Some(goes_on);
    params.progress_callback_user_data = ptr::from_ref(cancel).cast_mut().cast();

    // SAFETY: the name ends with a zero, and all that the parameters point to
    // lives until the end of this function.
    let model = unsafe { sys::llama_model_load_from_file(name.as_ptr(), params) };
    let model = NonNull::new(model).ok_or(LlamaModelLoadError::NullResult)?;
    // SAFETY: nobody else has the pointer, and `LlamaModel` is nothing but this
    // pointer. That is not promised to other crates, but the revision of the
    // wrapper is fixed.
    Ok(unsafe { mem::transmute::<NonNull<sys::llama_model>, LlamaModel>(model) })
}

unsafe extern "C" fn goes_on(_: f32, cancel: *mut c_void) -> bool {
    // SAFETY: `load` passes the flag, which it has borrowed for as long as this is called.
    let cancel = unsafe { &*cancel.cast::<AtomicBool>() };
    !cancel.load(Ordering::Relaxed)
}
