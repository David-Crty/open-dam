use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// A named transformation, delivered as `t_<name>`.
#[model]
pub struct Preset {
    pub id: u64,
    pub name: String,
    pub transformation: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Preset)]
pub struct PresetFactory;

impl PresetFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Preset> {
        create!(Preset {
            name: fake.unique().slug().replace('-', "_"),
            transformation: "c_fill,h_300,w_300",
        })
    }
}
