use djcs_application::RenderEventSink;
use djcs_contracts::RenderEventDto;
use tauri::{AppHandle, Emitter};
use tracing::warn;

pub const EVENT_RENDER_PROGRESS: &str = "render://progress";

#[derive(Debug, Clone)]
pub struct TauriRenderEventSink {
    app_handle: AppHandle,
}

impl TauriRenderEventSink {
    #[must_use]
    pub const fn new(app_handle: AppHandle) -> Self {
        Self { app_handle }
    }
}

impl RenderEventSink for TauriRenderEventSink {
    fn emit(&self, event: RenderEventDto) {
        if let Err(err) = self.app_handle.emit(EVENT_RENDER_PROGRESS, &event) {
            warn!(error = %err, "Failed emitting render event to frontend");
        }
    }
}
