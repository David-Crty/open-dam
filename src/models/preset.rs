use laravel::db::Condition;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Organization, Owned};
use crate::support::search::contains_pattern;

/// A named transformation, delivered as `t_<name>`.
#[model]
pub struct Preset {
    pub id: u64,
    pub organization_id: u64,
    pub name: String,
    pub transformation: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Preset {
    /// An organization's presets, by name.
    pub async fn for_organization(organization_id: u64) -> laravel::Result<Vec<Preset>> {
        Preset::query()
            .filter(Preset::organization_id.eq(organization_id))
            .order_by(Preset::name)
            .get()
            .await
    }

    /// Presets whose name, description, or transformation contain `search`, ignoring case.
    pub fn matching(search: &str) -> Condition {
        let pattern = contains_pattern(search);
        Preset::name.like(&pattern) | Preset::description.like(&pattern) | Preset::transformation.like(&pattern)
    }

    /// The names of an organization's presets, which is all the transformation editor needs.
    pub async fn names_for(organization_id: u64) -> laravel::Result<Vec<String>> {
        let presets = Self::for_organization(organization_id).await?;

        Ok(presets.into_iter().map(|preset| preset.name).collect())
    }
}

impl Owned for Preset {
    fn organization_id(&self) -> u64 {
        self.organization_id
    }
}

#[factory(Preset)]
pub struct PresetFactory;

impl PresetFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Preset> {
        create!(Preset {
            organization_id: Organization::DEFAULT_ID,
            name: fake.unique().slug().replace('-', "_"),
            transformation: "c_fill,h_300,w_300",
        })
    }
}
