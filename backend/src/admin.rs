use shared::State;
use utoipa_axum::{router::OpenApiRouter, routes};

/// Limits that keep a saved rule set to a sensible size.
const MAX_RULES: usize = 200;
const MAX_IDS_PER_RULE: usize = 500;
const MAX_PATH_LEN: usize = 255;

mod get {
    use serde::Serialize;
    use shared::{
        ApiError, GetState,
        models::user::GetPermissionManager,
        response::{ApiResponse, ApiResponseResult},
    };
    use sqlx::Row;
    use utoipa::ToSchema;

    use crate::rules::{PACKAGE, Rule, TabVisibilitySettings};

    #[derive(ToSchema, Serialize)]
    struct Egg {
        uuid: uuid::Uuid,
        name: String,
    }

    #[derive(ToSchema, Serialize)]
    struct Nest {
        uuid: uuid::Uuid,
        name: String,
        eggs: Vec<Egg>,
    }

    #[derive(ToSchema, Serialize)]
    struct Response {
        rules: Vec<Rule>,
        /// Every nest with its eggs, for the rule editor.
        nests: Vec<Nest>,
    }

    #[utoipa::path(get, path = "/rules", responses(
        (status = OK, body = inline(Response)),
        (status = UNAUTHORIZED, body = ApiError),
    ))]
    pub async fn route(state: GetState, permissions: GetPermissionManager) -> ApiResponseResult {
        permissions.has_admin_permission("nests.read")?;

        let rules = state
            .settings
            .get()
            .await?
            .get_extension_settings::<TabVisibilitySettings>(PACKAGE)?
            .rules
            .clone();

        let rows = sqlx::query(
            r#"
            SELECT nests.uuid AS nest_uuid, nests.name AS nest_name,
                nest_eggs.uuid AS egg_uuid, nest_eggs.name AS egg_name
            FROM nests
            LEFT JOIN nest_eggs ON nest_eggs.nest_uuid = nests.uuid
            ORDER BY nests.name, nests.uuid, nest_eggs.name
            "#,
        )
        .fetch_all(state.database.read())
        .await?;

        let mut nests: Vec<Nest> = Vec::new();
        for row in rows {
            let nest_uuid: uuid::Uuid = row.try_get("nest_uuid")?;
            if nests.last().is_none_or(|nest| nest.uuid != nest_uuid) {
                nests.push(Nest {
                    uuid: nest_uuid,
                    name: row.try_get("nest_name")?,
                    eggs: Vec::new(),
                });
            }

            let egg_uuid: Option<uuid::Uuid> = row.try_get("egg_uuid")?;
            if let (Some(uuid), Some(nest)) = (egg_uuid, nests.last_mut()) {
                nest.eggs.push(Egg {
                    uuid,
                    name: row.try_get("egg_name")?,
                });
            }
        }

        ApiResponse::new_serialized(Response { rules, nests }).ok()
    }
}

mod put {
    use axum::http::StatusCode;
    use serde::{Deserialize, Serialize};
    use shared::{
        ApiError, GetState,
        models::{admin_activity::GetAdminActivityLogger, user::GetPermissionManager},
        response::{ApiResponse, ApiResponseResult},
    };
    use utoipa::ToSchema;

    use crate::rules::{PACKAGE, Rule, TabVisibilitySettings};

    #[derive(ToSchema, Deserialize)]
    pub struct Payload {
        rules: Vec<Rule>,
    }

    #[derive(ToSchema, Serialize)]
    struct Response {
        rules: Vec<Rule>,
    }

    /// Drops rules that do nothing, merges duplicate paths and checks the limits.
    fn clean(rules: Vec<Rule>) -> Result<Vec<Rule>, String> {
        let mut cleaned: Vec<Rule> = Vec::new();

        for mut rule in rules {
            rule.path = rule.path.trim().to_string();
            if rule.path.is_empty() || rule.path.len() > super::MAX_PATH_LEN {
                return Err(format!("invalid tab path: {:?}", rule.path));
            }
            if rule.nests.len() > super::MAX_IDS_PER_RULE
                || rule.except_eggs.len() > super::MAX_IDS_PER_RULE
            {
                return Err(format!("too many nests or eggs for {}", rule.path));
            }
            rule.nests.sort();
            rule.nests.dedup();
            rule.except_eggs.sort();
            rule.except_eggs.dedup();
            if rule.is_empty() {
                continue;
            }
            if cleaned.iter().any(|other| other.path == rule.path) {
                return Err(format!("{} has more than one rule", rule.path));
            }
            cleaned.push(rule);
        }

        if cleaned.len() > super::MAX_RULES {
            return Err(format!("at most {} rules", super::MAX_RULES));
        }

        cleaned.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(cleaned)
    }

    #[utoipa::path(put, path = "/rules", responses(
        (status = OK, body = inline(Response)),
        (status = BAD_REQUEST, body = ApiError),
        (status = UNAUTHORIZED, body = ApiError),
    ), request_body = inline(Payload))]
    pub async fn route(
        state: GetState,
        permissions: GetPermissionManager,
        activity_logger: GetAdminActivityLogger,
        shared::Payload(data): shared::Payload<Payload>,
    ) -> ApiResponseResult {
        permissions.has_admin_permission("settings.update")?;

        let rules = match clean(data.rules) {
            Ok(rules) => rules,
            Err(error) => {
                return ApiResponse::error(&error)
                    .with_status(StatusCode::BAD_REQUEST)
                    .ok();
            }
        };

        let mut settings = state.settings.get_mut().await?;
        settings
            .get_mut_extension_settings::<TabVisibilitySettings>(PACKAGE)?
            .rules = rules.clone();
        settings.save().await?;

        activity_logger
            .log(
                "tab-visibility:update",
                serde_json::json!({ "rules": rules.len() }),
            )
            .await;

        ApiResponse::new_serialized(Response { rules }).ok()
    }

    #[cfg(test)]
    mod tests {
        use super::{Rule, clean};

        fn rule(path: &str, nests: &[u128]) -> Rule {
            Rule {
                path: path.into(),
                nests: nests.iter().copied().map(uuid::Uuid::from_u128).collect(),
                except_eggs: Vec::new(),
            }
        }

        #[test]
        fn drops_empty_rules_and_sorts() {
            let cleaned = clean(vec![
                rule("/z", &[1, 1]),
                rule("/a", &[]),
                rule(" /m ", &[2]),
            ]);
            let cleaned = cleaned.unwrap();
            assert_eq!(
                cleaned.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(),
                ["/m", "/z"]
            );
            assert_eq!(cleaned[1].nests.len(), 1);
        }

        #[test]
        fn rejects_duplicate_paths() {
            assert!(clean(vec![rule("/a", &[1]), rule("/a", &[2])]).is_err());
            assert!(clean(vec![rule("", &[1])]).is_err());
        }
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get::route))
        .routes(routes!(put::route))
        .with_state(state.clone())
}
