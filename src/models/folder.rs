use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Asset, Organization, Owned};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    Private,
}

#[model]
pub struct Folder {
    pub id: u64,
    pub organization_id: u64,
    pub parent_id: Option<u64>,
    pub name: String,
    pub visibility: Visibility,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(filter = Asset::is_active())]
    pub active_assets: HasMany<Asset>,
}

impl Folder {
    /// Finds a folder of the current organization, or responds with a `404`.
    pub async fn find_current(id: u64) -> laravel::Result<Folder> {
        Folder::query()
            .filter(Folder::id.eq(id) & Folder::organization_id.eq(Organization::current_id()?))
            .first_or_fail()
            .await
    }

    /// The folder an input names, when it names one of the current organization's folders.
    pub async fn find_current_optional(id: Option<u64>) -> laravel::Result<Option<Folder>> {
        match id {
            Some(id) => Ok(Some(Self::find_current(id).await?)),
            None => Ok(None),
        }
    }

    pub async fn children_of(organization_id: u64, parent: Option<u64>) -> laravel::Result<Vec<Folder>> {
        let filter = match parent {
            Some(id) => Folder::parent_id.eq(id),
            None => Folder::parent_id.is_null() & Folder::organization_id.eq(organization_id),
        };

        Folder::query().filter(filter).order_by(Folder::name).get().await
    }

    /// The folders from the root down to this one, this one included.
    pub async fn ancestry(&self) -> laravel::Result<Vec<Folder>> {
        let mut trail = vec![self.clone()];
        let mut parent = self.parent_id;

        while let Some(id) = parent {
            let Some(folder) = Folder::find(id).await? else {
                break;
            };
            parent = folder.parent_id;
            trail.push(folder);
        }

        trail.reverse();
        Ok(trail)
    }

    /// The IDs of this folder and every folder nested inside it.
    pub async fn subtree_ids(&self) -> laravel::Result<Vec<u64>> {
        let mut ids = vec![self.id];
        let mut frontier = vec![self.id];

        while !frontier.is_empty() {
            frontier = Folder::query()
                .filter(Folder::parent_id.is_in(frontier))
                .pluck(Folder::id)
                .await?;
            ids.extend(&frontier);
        }

        Ok(ids)
    }

    /// Whether `folder` is this folder or sits somewhere inside it.
    pub async fn contains(&self, folder: &Folder) -> laravel::Result<bool> {
        Ok(folder.ancestry().await?.iter().any(|ancestor| ancestor.id == self.id))
    }

    pub async fn name_taken(
        organization_id: u64,
        parent: Option<u64>,
        name: &str,
        ignore: Option<u64>,
    ) -> laravel::Result<bool> {
        let mut query = Folder::query().filter(Folder::name.eq(name) & Folder::organization_id.eq(organization_id));
        query = match parent {
            Some(id) => query.filter(Folder::parent_id.eq(id)),
            None => query.filter(Folder::parent_id.is_null()),
        };
        if let Some(id) = ignore {
            query = query.filter(Folder::id.ne(id));
        }

        query.exists().await
    }
}

impl Owned for Folder {
    fn organization_id(&self) -> u64 {
        self.organization_id
    }
}

#[factory(Folder)]
pub struct FolderFactory;

impl FolderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Folder> {
        create!(Folder {
            organization_id: Organization::DEFAULT_ID,
            name: fake.unique().word(),
            visibility: Visibility::Public,
        })
    }

    pub fn private(self) -> Self {
        self.state(|folder, _| folder.visibility(Visibility::Private))
    }

    pub fn inside(self, parent: &Folder) -> Self {
        let parent_id = parent.id;
        self.state(move |folder, _| folder.parent_id(parent_id))
    }
}
