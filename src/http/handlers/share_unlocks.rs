use laravel::hash::{self, Password};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::shared;

#[laravel::input]
#[validate(anyone)]
pub struct Unlock {
    #[validate(required)]
    password: Password,
}

pub async fn store(Params(token): Params<String>, form: ValidRequest<Unlock>) -> laravel::Result<Redirect> {
    let link = shared::find_active(&token).await?;
    let limit = Limit::per_minute(10);
    let key = format!("share-unlock:{}|{}", link.id, form.request().ip());
    rate_limit::check(&key, limit).await??;

    let matches = match &link.password {
        Some(hash) => hash::check(&form.password, hash).await,
        None => true,
    };
    if !matches {
        rate_limit::hit(&key, limit).await?;
        invalid!(password => "That password isn't right.");
    }

    form.request().session()?.put(&shared::unlock_key(&link), true);

    Ok(redirect!(shared::show, &token))
}
