use laravel::prelude::*;
use serde_json::{Value, json};

use crate::rules::ValidTransformation;
use crate::support::transformations::Transformation;

#[laravel::input]
#[validate(authenticated)]
pub struct ParseRequest {
    #[serde(default)]
    #[validate(max_length(1000), ValidTransformation::new())]
    transformation: String,
}

/// Breaks a transformation string into the steps the transformation editor shows.
pub async fn store(Valid(form): Valid<ParseRequest>) -> laravel::Result<Json<Value>> {
    let transformation = Transformation::parse(&form.transformation)?;

    Ok(Json(
        json!({ "transformation": transformation, "steps": transformation.steps }),
    ))
}
