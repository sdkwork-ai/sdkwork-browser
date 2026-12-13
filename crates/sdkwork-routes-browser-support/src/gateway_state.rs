use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use sdkwork_browser_platform_service::{BrowserConfig, BrowserPlatform};
use sdkwork_web_core::WebRequestContext;
use tokio::sync::Mutex as AsyncMutex;

use crate::problem::{BrowserApiError, BrowserApiProblem};

/// Gateway state partitioned by authenticated subject scope.
///
/// Every browser platform (engine, tabs, agent, MCP tools) is owned by
/// exactly one `(tenant_id, organization_id, user_id)` scope: a caller
/// only ever receives the platform instance created for its own scope,
/// so tabs, pages and tool invocations can never cross tenant,
/// organization or user boundaries. Platforms are created lazily from
/// the startup-validated [`BrowserConfig`] on first use per scope.
#[derive(Clone)]
pub struct BrowserGatewayState {
    config: BrowserConfig,
    platforms: Arc<Mutex<HashMap<String, Arc<AsyncMutex<BrowserPlatform>>>>>,
}

impl BrowserGatewayState {
    pub fn new(platform: BrowserPlatform) -> Self {
        // The prebuilt platform validated the configuration at startup
        // (fail-fast); per-scope instances are bootstrapped lazily from
        // the same config so no scope can inherit another scope's tabs.
        let config = platform.config().clone();
        Self {
            config,
            platforms: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn with_config(config: BrowserConfig) -> Self {
        Self {
            config,
            platforms: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Resolve (creating on first use) the platform owned by the
    /// caller's authenticated scope. Fails closed with 401 when the
    /// request carries no authenticated tenant/user subject.
    pub fn platform_for_scope(
        &self,
        context: Option<&WebRequestContext>,
    ) -> Result<Arc<AsyncMutex<BrowserPlatform>>, BrowserApiProblem> {
        let unauthorized = |message: &str| {
            BrowserApiProblem::from(BrowserApiError::new(
                axum::http::StatusCode::UNAUTHORIZED,
                message.to_string(),
            ))
        };
        let context = context
            .ok_or_else(|| unauthorized("authenticated request context is required"))?;
        let principal = context
            .principal
            .as_ref()
            .ok_or_else(|| unauthorized("authenticated principal is required"))?;
        let tenant_id = principal.tenant_id().trim();
        let user_id = principal.user_id().trim();
        if tenant_id.is_empty() || user_id.is_empty() {
            return Err(unauthorized(
                "authenticated tenant and user scope is required",
            ));
        }
        let organization_id = principal
            .organization_id()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("0");
        let key = format!("{tenant_id}|{organization_id}|{user_id}");

        let mut platforms = self
            .platforms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(platform) = platforms.get(&key) {
            return Ok(Arc::clone(platform));
        }
        let platform = BrowserPlatform::bootstrap(self.config.clone())
            .map_err(BrowserApiProblem::from)?;
        let platform = Arc::new(AsyncMutex::new(platform));
        platforms.insert(key, Arc::clone(&platform));
        Ok(platform)
    }
}
