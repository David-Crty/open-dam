use laravel::prelude::*;
use laravel::validation::invalid;
use open_dam_sdk::transformation::{Format, Transformation};
use open_dam_sdk::{FetchRequest, Source};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{Organization, OrganizationSettings, Permission, StorageLocation, User};
use crate::rules::ValidTransformation;
use crate::support::delivery::MediaUrls;
use crate::support::sources;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    Storage,
    S3,
    Url,
    Local,
}

#[laravel::input]
#[validate(authorize(Permission::FetchImages))]
pub struct FetchForm {
    source: SourceType,
    #[validate(required_if(source, "storage"))]
    location_id: Option<u64>,
    #[validate(required_if(source, "s3"), max_length(63))]
    bucket: Option<String>,
    #[validate(required_if(source, "s3"), max_length(1024))]
    key: Option<String>,
    #[validate(max_length(64))]
    region: Option<String>,
    #[validate(url, max_length(1000))]
    endpoint: Option<String>,
    #[validate(required_if(source, "url"), url, max_length(2000))]
    url: Option<String>,
    #[validate(required_if(source, "local"), max_length(1024))]
    path: Option<String>,
    #[serde(default)]
    #[validate(max_length(1000), ValidTransformation::new())]
    transformation: String,
}

impl FetchForm {
    fn source(self) -> Source {
        match self.source {
            SourceType::Storage => Source::Storage {
                location: self.location_id.unwrap_or_default(),
                path: self.path.unwrap_or_default(),
            },
            SourceType::S3 => Source::S3 {
                bucket: self.bucket.unwrap_or_default(),
                key: self.key.unwrap_or_default(),
                region: self.region,
                endpoint: self.endpoint,
            },
            SourceType::Url => Source::Url {
                url: self.url.unwrap_or_default(),
            },
            SourceType::Local => Source::Local {
                path: self.path.unwrap_or_default(),
            },
        }
    }
}

/// Signs the URLs that fetch a source, untouched and transformed, for the current organization.
pub async fn store(user: Authenticated<User>, Valid(form): Valid<FetchForm>) -> laravel::Result<Json<Value>> {
    laravel::abort_unless(OrganizationSettings::current().await?.dynamic_images, 404)?;
    if form.source == SourceType::Storage && form.path.is_none() {
        invalid!(path => "The path field is required.");
    }
    if let Some(id) = form.location_id.filter(|_| form.source == SourceType::Storage) {
        let location = StorageLocation::find(id).await?.or_abort(404)?;
        user.authorize(Permission::FetchImages, &location).await?;
    }

    let transformation = Transformation::parse(&form.transformation)?;
    let request = FetchRequest {
        organization: Organization::current_id()?,
        source: form.source(),
    };
    request.source.check()?;
    sources::ensure_reachable(&request.source).await?;

    let extension = transformation.fixed_format().map(Format::name);
    let canonical = transformation.to_string();
    let urls = MediaUrls::of(request.organization).await?;

    Ok(Json(json!({
        "url": urls.fetch(&request, &canonical, extension),
        "original": urls.fetch(&request, "", None),
        "transformation": canonical,
        "request": request,
    })))
}
