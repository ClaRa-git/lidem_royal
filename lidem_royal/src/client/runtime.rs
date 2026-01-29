use std::sync::OnceLock;
use tokio::runtime::Runtime;

/// Runtime Tokio global partagé pour les appels réseau.
static TOKIO_RUNTIME: OnceLock<Runtime> = OnceLock::new();

pub fn get_runtime() -> &'static Runtime {
    TOKIO_RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("http-worker")
            .enable_all()
            .build()
            .expect("failed to create tokio runtime")
    })
}
