use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    Private,
}

#[model]
pub struct Folder {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub name: String,
    pub visibility: Visibility,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Folder {
    pub async fn children_of(parent: Option<u64>) -> laravel::Result<Vec<Folder>> {
        let filter = match parent {
            Some(id) => Folder::parent_id.eq(id),
            None => Folder::parent_id.is_null(),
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

    pub async fn name_taken(parent: Option<u64>, name: &str, ignore: Option<u64>) -> laravel::Result<bool> {
        let mut query = Folder::query().filter(Folder::name.eq(name));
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

#[factory(Folder)]
pub struct FolderFactory;

impl FolderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Folder> {
        create!(Folder {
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
