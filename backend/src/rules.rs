use serde::{Deserialize, Serialize};
use shared::extensions::settings::{
    ExtensionSettings, SettingsDeserializeExt, SettingsDeserializer, SettingsSerializeExt,
    SettingsSerializer,
};
use utoipa::ToSchema;

/// The extension's settings key, which is also its package name.
pub const PACKAGE: &str = "dev.tylerbravin.tabvisibility";

/// When one server tab is shown.
#[derive(ToSchema, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The tab's route path, as the panel and extensions register it (e.g. `/plugins`).
    pub path: String,
    /// Show the tab only on servers whose egg is in one of these nests. Empty means every nest.
    #[serde(default)]
    pub nests: Vec<uuid::Uuid>,
    /// Hide the tab on servers using these eggs, even when their nest is allowed.
    #[serde(default)]
    pub except_eggs: Vec<uuid::Uuid>,
}

impl Rule {
    /// Whether this rule hides its tab on a server with the given egg and nest.
    pub fn hides(&self, egg: uuid::Uuid, nest: Option<uuid::Uuid>) -> bool {
        if self.except_eggs.contains(&egg) {
            return true;
        }

        !self.nests.is_empty() && !nest.is_some_and(|nest| self.nests.contains(&nest))
    }

    /// A rule with no nests and no exceptions does nothing and is not stored.
    pub fn is_empty(&self) -> bool {
        self.nests.is_empty() && self.except_eggs.is_empty()
    }
}

#[derive(Default)]
pub struct TabVisibilitySettings {
    pub rules: Vec<Rule>,
}

#[async_trait::async_trait]
impl SettingsSerializeExt for TabVisibilitySettings {
    async fn serialize(
        &self,
        serializer: SettingsSerializer,
    ) -> Result<SettingsSerializer, anyhow::Error> {
        Ok(serializer.write_serde_setting("rules", &self.rules)?)
    }
}

pub struct TabVisibilitySettingsDeserializer;

#[async_trait::async_trait]
impl SettingsDeserializeExt for TabVisibilitySettingsDeserializer {
    async fn deserialize_boxed(
        &self,
        deserializer: SettingsDeserializer<'_>,
    ) -> Result<ExtensionSettings, anyhow::Error> {
        let rules: Option<Vec<Rule>> = deserializer.read_serde_setting("rules")?;

        Ok(Box::new(TabVisibilitySettings {
            rules: rules.unwrap_or_default(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::Rule;

    fn id(n: u128) -> uuid::Uuid {
        uuid::Uuid::from_u128(n)
    }

    fn rule(nests: &[u128], except_eggs: &[u128]) -> Rule {
        Rule {
            path: "/plugins".into(),
            nests: nests.iter().copied().map(id).collect(),
            except_eggs: except_eggs.iter().copied().map(id).collect(),
        }
    }

    #[test]
    fn nest_list_limits_where_a_tab_shows() {
        let minecraft_only = rule(&[1], &[]);
        assert!(!minecraft_only.hides(id(10), Some(id(1))));
        assert!(minecraft_only.hides(id(20), Some(id(2))));
        assert!(minecraft_only.hides(id(30), None));
    }

    #[test]
    fn excepted_eggs_hide_even_in_an_allowed_nest() {
        let minecraft_but_not_bedrock = rule(&[1], &[11]);
        assert!(!minecraft_but_not_bedrock.hides(id(10), Some(id(1))));
        assert!(minecraft_but_not_bedrock.hides(id(11), Some(id(1))));
    }

    #[test]
    fn no_nests_means_everywhere_except_the_listed_eggs() {
        let everywhere_but_one = rule(&[], &[11]);
        assert!(!everywhere_but_one.hides(id(10), Some(id(1))));
        assert!(everywhere_but_one.hides(id(11), Some(id(1))));
        assert!(rule(&[], &[]).is_empty());
    }
}
