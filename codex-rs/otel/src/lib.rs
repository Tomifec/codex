pub mod config;

pub mod otel_event_manager;
#[cfg(feature = "otel")]
pub mod otel_provider;

#[cfg(feature = "otel")]
pub mod otel_trace_manager;

#[cfg(not(feature = "otel"))]
mod imp {
    use reqwest::header::HeaderMap;
    use tracing::Span;

    pub struct OtelProvider;

    impl OtelProvider {
        pub fn from(_settings: &crate::config::OtelSettings) -> Option<Self> {
            None
        }

        pub fn headers(_span: &Span) -> HeaderMap {
            HeaderMap::new()
        }
    }
}

#[cfg(not(feature = "otel"))]
pub use imp::OtelProvider;
