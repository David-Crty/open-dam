use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::derivatives;
use crate::http::resources::AssetResource;
use crate::models::{Asset, Organization, Permission, Preset, User};
use crate::support::transformations::Transformation;

#[laravel::input]
#[validate(authorize(Permission::ManagePresets))]
pub struct PresetForm {
    #[transform(lowercase)]
    #[validate(required, max_length(64), regex(r"\A[a-z0-9_-]+\z"))]
    name: String,
    #[validate(required, max_length(1000))]
    transformation: String,
    #[validate(max_length(1000))]
    description: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(Permission::ViewAssets, ()).await?;
    let organization_id = Organization::current_id()?;

    let presets = Preset::query()
        .filter(Preset::organization_id.eq(organization_id))
        .order_by(Preset::name)
        .get()
        .await?;
    let samples = Asset::query()
        .filter(Asset::organization_id.eq(organization_id) & Asset::is_active())
        .filter(Asset::extension.is_in(["jpg", "png", "webp", "gif"]))
        .latest(Asset::created_at)
        .limit(12)
        .get()
        .await?;

    Ok(inertia::render(
        "Presets/Index",
        props! { presets, samples => AssetResource::many(samples).await? },
    ))
}

pub async fn store(Valid(form): Valid<PresetForm>) -> laravel::Result<Redirect> {
    let organization_id = Organization::current_id()?;
    let transformation = validated_transformation(&form.transformation)?;
    let taken = Preset::query()
        .filter(Preset::organization_id.eq(organization_id) & Preset::name.eq(&form.name))
        .exists()
        .await?;
    if taken {
        invalid!(name => "A preset with this name already exists.");
    }

    create!(Preset {
        organization_id,
        name: &form.name,
        transformation,
        description: form.description,
    })
    .await?;
    inertia::flash("toast", "Preset created.")?;

    Ok(redirect!(index))
}

pub async fn update(
    user: Authenticated<User>,
    mut preset: Preset,
    Valid(form): Valid<PresetForm>,
) -> laravel::Result<Redirect> {
    user.authorize(Permission::ManagePresets, &preset).await?;
    let transformation = validated_transformation(&form.transformation)?;
    let taken = Preset::query()
        .filter(Preset::organization_id.eq(preset.organization_id))
        .filter(Preset::name.eq(&form.name) & Preset::id.ne(preset.id))
        .exists()
        .await?;
    if taken {
        invalid!(name => "A preset with this name already exists.");
    }

    let previous_name = preset.name.clone();
    preset
        .update()
        .name(&form.name)
        .transformation(&transformation)
        .description(form.description)
        .await?;
    derivatives::forget_preset(preset.organization_id, &previous_name).await?;
    inertia::flash("toast", "Preset saved. Its cached renditions will be regenerated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, preset: Preset) -> laravel::Result<Redirect> {
    user.authorize(Permission::ManagePresets, &preset).await?;

    let (organization_id, name) = (preset.organization_id, preset.name.clone());
    preset.delete().await?;
    derivatives::forget_preset(organization_id, &name).await?;
    inertia::flash("toast", "Preset deleted.")?;

    Ok(redirect!(index))
}

/// Parses a preset's transformation into its canonical form, which can't name other presets.
fn validated_transformation(input: &str) -> laravel::Result<String> {
    let parsed = match Transformation::parse(input) {
        Ok(parsed) => parsed,
        Err(error) => invalid!(transformation => error.to_string()),
    };
    if parsed.is_empty() {
        invalid!(transformation => "The transformation needs at least one parameter.");
    }
    if !parsed.preset_names().is_empty() {
        invalid!(transformation => "A preset can't use another preset.");
    }

    Ok(parsed.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn preset_names_match_the_delivery_syntax() {
        assert!(crate::support::transformations::is_preset_name("hero_banner-2x"));
    }
}
