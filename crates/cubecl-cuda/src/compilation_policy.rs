//! COSMol policy: compilation is opt-in; a miss terminates before any compiler runs.
use std::sync::atomic::{AtomicBool, Ordering};

static ALLOW_COMPILATION: AtomicBool = AtomicBool::new(false);

/// Explicitly permit compilation for this process (for example during prewarming).
pub fn allow_compilation() {
    ALLOW_COMPILATION.store(true, Ordering::Release);
}

pub(crate) fn require_compilation(stage: &str, kernel: &str, target: &str) {
    if !ALLOW_COMPILATION.load(Ordering::Acquire) {
        eprintln!(
            "COMPILATION_BLOCKED stage={stage} target={target} kernel={kernel}; \
             cache miss: pass --allow-compile to prewarm this executable and workload"
        );
        // Exit the entire worker, including asynchronous GPU dispatch threads.
        // Returning an ordinary launch error could let a dispatcher try other kernels.
        std::process::exit(78);
    }
    eprintln!("COMPILATION_STARTED stage={stage} target={target} kernel={kernel}");
}
