//! Tokio con un solo hilo de trabajo: el ejecutor de iced crea uno por núcleo.

use std::io;

use tokio::runtime::{Builder, Runtime};

pub struct Ejecutor(Runtime);

impl iced::Executor for Ejecutor {
    fn new() -> io::Result<Self> {
        Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .map(Self)
    }

    fn spawn(&self, tarea: impl Future<Output = ()> + Send + 'static) {
        drop(self.0.spawn(tarea));
    }

    fn block_on<T>(&self, tarea: impl Future<Output = T>) -> T {
        self.0.block_on(tarea)
    }

    fn enter<R>(&self, f: impl FnOnce() -> R) -> R {
        let _guardia = self.0.enter();
        f()
    }
}
