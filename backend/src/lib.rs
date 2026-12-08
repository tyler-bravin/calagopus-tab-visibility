use std::sync::Arc;

use shared::{
    State,
    extensions::{Extension, ExtensionRouteBuilder, settings::ExtensionSettingsDeserializer},
};

mod admin;
mod client;
mod rules;

const ROUTE_PREFIX: &str = "/extensions/dev.tylerbravin.tabvisibility";

#[derive(Default)]
pub struct ExtensionStruct;

#[async_trait::async_trait]
impl Extension for ExtensionStruct {
    async fn initialize_router(
        &mut self,
        state: State,
        builder: ExtensionRouteBuilder,
    ) -> ExtensionRouteBuilder {
        // /api/admin/extensions/dev.tylerbravin.tabvisibility/rules
        // /api/client/servers/{server}/extensions/dev.tylerbravin.tabvisibility/hidden
        builder
            .add_admin_api_router(|router| router.nest(ROUTE_PREFIX, admin::router(&state)))
            .add_client_server_api_router(|router| {
                router.nest(ROUTE_PREFIX, client::router(&state))
            })
    }

    async fn settings_deserializer(&self, _state: State) -> ExtensionSettingsDeserializer {
        Arc::new(rules::TabVisibilitySettingsDeserializer)
    }
}
