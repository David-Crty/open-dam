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
