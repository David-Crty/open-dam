use laravel::db::Json;
use laravel::model::create;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Folder, Preset, StorageLocation, User, Visibility};

/// A CC0 image from `resources/sample-library`, credited in its `CREDITS.md`.
struct SampleImage {
    filename: &'static str,
    image: &'static [u8],
    alt_text: &'static str,
    credit: &'static str,
    tags: &'static [&'static str],
}

macro_rules! sample {
    ($filename:literal, $alt_text:literal, $credit:literal, $tags:expr) => {
        SampleImage {
            filename: $filename,
            image: include_bytes!(concat!("../../resources/sample-library/", $filename)),
            alt_text: $alt_text,
            credit: $credit,
            tags: &$tags,
        }
    };
}

const MARKETING_IMAGES: [SampleImage; 3] = [
    sample!(
        "mountain-lake.jpg",
        "A calm lake below forested mountains",
        "Bonnie Moreland",
        ["landscape", "nature"]
    ),
    sample!(
        "beach-sunset.jpg",
        "The sun setting over a sandy beach",
        "Loomhigh223555",
        ["landscape", "sea"]
    ),
    sample!(
        "city-skyline-at-night.jpg",
        "Ho Chi Minh City's skyline lit up at night",
        "Tran Van Ngoc",
        ["city", "night"]
    ),
];

const CAMPAIGN_IMAGES: [SampleImage; 3] = [
    sample!(
        "coffee-cup.jpg",
        "A cup of coffee surrounded by coffee beans",
        "mcfoodie",
        ["food", "coffee"]
    ),
    sample!(
        "vegetable-salad.jpg",
        "A bowl of fresh vegetable salad",
        "Pixel.la Free Stock Photos",
        ["food"]
    ),
    sample!(
        "purple-orchids.jpg",
        "Close-up of purple orchid flowers",
        "Cyrill",
        ["nature", "flowers"]
    ),
];

const INTERNAL_IMAGES: [SampleImage; 2] = [
    sample!(
        "desk-with-laptop.jpg",
        "A laptop, books, and pencils on a wooden desk",
        "Aleks Dorohovich",
        ["office"]
    ),
    sample!(
        "modernist-staircase.jpg",
        "A spiral staircase seen from below",
        "Bart Lumber",
        ["architecture"]
    ),
];

const UNFILED_IMAGES: [SampleImage; 2] = [
    sample!(
        "portrait-of-a-woman.jpg",
        "Painted portrait of a woman in a dark dress",
        "Henri Fantin-Latour",
        ["art", "portrait"]
    ),
    sample!(
        "white-dog.png",
        "Line drawing of a small white dog on a transparent background",
        "Kissmykumbaya",
        ["illustration", "animals"]
    ),
];

/// Fills an organization's library with folders, presets, and public-domain images to explore,
/// stored in its default storage location and credited to `owner` as the uploader.
pub async fn install(organization_id: u64, owner: &User) -> laravel::Result<()> {
    let location = StorageLocation::default_for(organization_id).await?.or_abort(500)?;

    let marketing = create!(Folder {
        organization_id,
        name: "Marketing",
        visibility: Visibility::Public
    })
    .await?;
    let campaigns = create!(Folder {
        organization_id,
        parent_id: marketing.id,
        name: "Campaigns",
        visibility: Visibility::Public
    })
    .await?;
    let internal = create!(Folder {
        organization_id,
        name: "Internal",
        visibility: Visibility::Private
    })
    .await?;

    create!([
        Preset {
            organization_id,
            name: "thumbnail",
            transformation: "c_fill,w_300,h_300,f_auto",
            description: "Square library thumbnail"
        },
        Preset {
            organization_id,
            name: "hero",
            transformation: "c_fill,w_1600,h_900,f_auto",
            description: "Homepage hero"
        },
        Preset {
            organization_id,
            name: "og-image",
            transformation: "c_fill,w_1200,h_630,f_jpg",
            description: "Social card"
        },
    ])
    .await?;

    for (folder, samples) in [
        (Some(&marketing), MARKETING_IMAGES.as_slice()),
        (Some(&campaigns), CAMPAIGN_IMAGES.as_slice()),
        (Some(&internal), INTERNAL_IMAGES.as_slice()),
        (None, UNFILED_IMAGES.as_slice()),
    ] {
        for sample in samples {
            let mut asset = actions::assets::import(sample.image, sample.filename, folder, owner, &location).await?;
            asset
                .update()
                .alt_text(sample.alt_text)
                .description(format!("By {}, CC0, from Wikimedia Commons.", sample.credit))
                .tags(Json(sample.tags.iter().map(ToString::to_string).collect::<Vec<_>>()))
                .await?;
        }
    }

    Ok(())
}
