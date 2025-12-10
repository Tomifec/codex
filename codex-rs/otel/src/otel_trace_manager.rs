use crate::otel_provider::traceparent_context_from_env;
use codex_protocol::ConversationId;
use codex_protocol::protocol::SessionSource;
use tracing::Span;
use tracing::info_span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

#[derive(Debug, Clone)]
pub struct OtelTraceManager {
    session_span: Span,
}

impl OtelTraceManager {
    pub fn new(conversation_id: ConversationId, session_source: SessionSource) -> Self {
        let session_span = info_span!("new_session", conversation_id=%conversation_id, session_source=%session_source);

        if let Some(context) = traceparent_context_from_env() {
            session_span.set_parent(context);
        }

        Self { session_span }
    }

    pub fn current_span(&self) -> &Span {
        &self.session_span
    }
}
