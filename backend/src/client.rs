use shared::State;
use utoipa_axum::{router::OpenApiRouter, routes};

mod hidden {
    use serde::Serialize;
    use shared::{
        ApiError, GetState,
        models::server::GetServer,
        response::{ApiResponse, ApiResponseResult},
    };
    use utoipa::ToSchema;

    use crate::rules::{PACKAGE, TabVisibilitySettings};

    #[derive(ToSchema, Serialize)]
    struct Response {
        /// Route paths of the tabs to leave out of this server's sidebar.
        paths: Vec<String>,
    }

    #[utoipa::path(get, path = "/hidden", params(
        (
            "server" = uuid::Uuid,
            description = "The server ID",
            example = "123e4567-e89b-12d3-a456-426614174000",
        ),
    ), responses(
        (status = OK, body = inline(Response)),
        (status = UNAUTHORIZED, body = ApiError),
    ))]
    pub async fn route(state: GetState, server: GetServer) -> ApiResponseResult {
        // Anyone who can open the server may know which of its tabs are hidden: the list
        // only says which sidebar links to leave out, and holds no other data.
        let settings = state.settings.get().await?;
        let rules = &settings
            .get_extension_settings::<TabVisibilitySettings>(PACKAGE)?
            .rules;

        if rules.is_empty() {
            return ApiResponse::new_serialized(Response { paths: Vec::new() }).ok();
        }

        let egg = server.egg.uuid;
        let nest: Option<uuid::Uuid> =
            sqlx::query_scalar("SELECT nest_uuid FROM nest_eggs WHERE uuid = $1")
                .bind(egg)
                .fetch_optional(state.database.read())
                .await?;

        let paths = rules
            .iter()
            .filter(|rule| rule.hides(egg, nest))
            .map(|rule| rule.path.clone())
            .collect();

        ApiResponse::new_serialized(Response { paths }).ok()
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(hidden::route))
        .with_state(state.clone())
}
