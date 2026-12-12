use laravel::db::Builder;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Organization, Owned};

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
    /// An organization's presets by name, narrowed to those whose name, description, or
    /// transformation contain `search`, ignoring case.
    pub fn search(organization_id: u64, search: Option<&str>) -> Builder<Preset> {
        let query = Preset::query().filter(Preset::organization_id.eq(organization_id));
        let query = match search.map(str::trim) {
            Some(search) => query.filter(
                Preset::name.contains(search)
                    | Preset::description.contains(search)
                    | Preset::transformation.contains(search),
            ),
            None => query,
        };

        query.order_by(Preset::name)
    }

    /// The names of an organization's presets, which is all the transformation editor needs.
    pub async fn names_for(organization_id: u64) -> laravel::Result<Vec<String>> {
        Self::search(organization_id, None).pluck(Preset::name).await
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
