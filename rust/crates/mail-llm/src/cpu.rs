//! What the processor can do and how much of it to use.

use std::thread;

use llama_cpp_sys_2 as sys;

/// An instruction set: its name, whether ggml was compiled for it, whether this CPU has it.
type Feature = (&'static str, bool, bool);

/// ggml is compiled for fixed instruction sets (see `tools/env-*.sh`) and does
/// not look at the CPU. An older one kills the process at the first of them,
/// so ask before anything else of llama.cpp runs.
pub fn missing_feature() -> Option<&'static str> {
    first_missing(&features())
}

fn first_missing(features: &[Feature]) -> Option<&'static str> {
    features
        .iter()
        .find(|(_, compiled, present)| *compiled && !*present)
        .map(|(name, ..)| *name)
}

/// Turns one of ggml's `ggml_cpu_has_*` questions into a bool.
macro_rules! compiled {
    ($question:ident) => {
        // SAFETY: returns a constant that the compiler flags of ggml decide.
        unsafe { sys::$question() != 0 }
    };
}

#[cfg(target_arch = "aarch64")]
fn features() -> Vec<Feature> {
    use std::arch::is_aarch64_feature_detected as present;
    vec![
        (
            "dotprod",
            compiled!(ggml_cpu_has_dotprod),
            present!("dotprod"),
        ),
        ("fp16", compiled!(ggml_cpu_has_fp16_va), present!("fp16")),
        (
            "i8mm",
            compiled!(ggml_cpu_has_matmul_int8),
            present!("i8mm"),
        ),
    ]
}

#[cfg(target_arch = "x86_64")]
fn features() -> Vec<Feature> {
    use std::arch::is_x86_feature_detected as present;
    vec![
        ("AVX2", compiled!(ggml_cpu_has_avx2), present!("avx2")),
        ("FMA", compiled!(ggml_cpu_has_fma), present!("fma")),
        ("F16C", compiled!(ggml_cpu_has_f16c), present!("f16c")),
        ("BMI2", compiled!(ggml_cpu_has_bmi2), present!("bmi2")),
    ]
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
fn features() -> Vec<Feature> {
    Vec::new()
}

/// llama.cpp's threads wait for each other many times per token. With more of
/// them than there are free fast cores, a busy machine becomes fifty times slower.
pub fn threads() -> u32 {
    thread::available_parallelism().map_or(4, |cores| cores.get().min(4) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feature_is_missing_only_when_ggml_needs_it() {
        let features = [
            ("not compiled", false, false),
            ("both", true, true),
            ("only present", false, true),
        ];
        assert_eq!(first_missing(&features), None);
        assert_eq!(first_missing(&[("AVX2", true, false)]), Some("AVX2"));
    }

    #[test]
    fn this_machine_can_run_its_own_build() {
        assert_eq!(missing_feature(), None);
    }

    #[test]
    fn some_cores_stay_free() {
        assert!((1..=4).contains(&threads()));
    }
}
