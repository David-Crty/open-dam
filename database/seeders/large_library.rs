use laravel::db::{self, Json, seeder};
use laravel::model::{create, row};
use laravel::time::{Timestamp, civil};

use crate::models::{Asset, Folder, Organization, Preset, ShareLink, User, Visibility};
use crate::support::transformations::Transformation;

const ASSETS: usize = 50_000;
const SHARE_LINKS: usize = 2_500;
const BATCH: usize = 1_000;
const FIRST_YEAR: i16 = 2023;
const LAST_YEAR: i16 = 2026;

const AREAS: [&str; 12] = [
    "Brand",
    "Products",
    "Campaigns",
    "Events",
    "Press",
    "Social media",
    "Website",
    "Retail",
    "People",
    "Partners",
    "Photography",
    "Archive",
];
const PROJECTS: [&str; 24] = [
    "Spring launch",
    "Summer sale",
    "Back to school",
    "Black Friday",
    "Holiday gifts",
    "New year",
    "Trade show",
    "Annual report",
    "Customer stories",
    "Store openings",
    "Product photos",
    "Team portraits",
    "Office life",
    "Newsletter",
    "Partner kit",
    "Rebrand",
    "Lookbook",
    "Pop-up store",
    "Webinar series",
    "Sustainability",
    "Anniversary",
    "Recruiting",
    "App store",
    "Packaging",
];
const SUBFOLDERS: [&str; 5] = ["Selects", "Raw", "Exports", "Social cuts", "Print"];
const SUBJECTS: [&str; 24] = [
    "product shot",
    "lifestyle photo",
    "banner",
    "hero image",
    "team portrait",
    "storefront",
    "packshot",
    "flat lay",
    "event photo",
    "speaker on stage",
    "office interior",
    "social post",
    "story cover",
    "newsletter header",
    "ad visual",
    "detail shot",
    "landscape",
    "backdrop",
    "mood board",
    "illustration",
    "poster",
    "billboard",
    "catalog page",
    "thumbnail",
];
const ADJECTIVES: [&str; 16] = [
    "Autumn",
    "Spring",
    "Summer",
    "Winter",
    "Bold",
    "Minimal",
    "Bright",
    "Dark",
    "Warm",
    "Cool",
    "Outdoor",
    "Studio",
    "Vintage",
    "Modern",
    "Final",
    "Alternate",
];
const TAGS: [&str; 30] = [
    "approved",
    "draft",
    "print",
    "web",
    "social",
    "hero",
    "product",
    "people",
    "outdoor",
    "studio",
    "food",
    "city",
    "nature",
    "office",
    "event",
    "brand",
    "logo",
    "seasonal",
    "sale",
    "press",
    "partner",
    "licensed",
    "internal",
    "retouched",
    "raw",
    "portrait",
    "landscape",
    "square",
    "vertical",
    "archive",
];
const PRESET_USES: [(&str, u32, u32); 15] = [
    ("thumb", 1, 1),
    ("card", 4, 3),
    ("hero", 16, 9),
    ("banner", 3, 1),
    ("avatar", 1, 1),
    ("gallery", 3, 2),
    ("product", 1, 1),
    ("story", 9, 16),
    ("newsletter", 2, 1),
    ("social", 1, 1),
    ("og", 40, 21),
    ("lightbox", 3, 2),
    ("tile", 4, 5),
    ("cover", 21, 9),
    ("print", 2, 3),
];
const PRESET_WIDTHS: [u32; 10] = [120, 240, 320, 480, 640, 800, 1024, 1280, 1600, 1920];
const CLIENTS: [&str; 12] = [
    "the agency",
    "press",
    "Acme Retail",
    "Northwind",
    "the printer",
    "the photographer",
    "Globex",
    "partners",
    "the board",
    "Initech",
    "the web team",
    "Umbrella Co",
];

/// A library after years of use, to try pagination and performance at scale. Runs on top of the
/// default seeder, reusing the sample library's stored images for every asset:
/// `cargo run -- db:seed large_library`.
#[seeder(without_events)]
pub async fn large_library() -> laravel::Result<()> {
    let organization_id = Organization::DEFAULT_ID;
    let samples = Asset::query()
        .filter(Asset::organization_id.eq(organization_id) & Asset::is_active())
        .get()
        .await?;
    if samples.is_empty() {
        return Err(laravel::Error::msg(
            "Run the default seeder first: its images back every asset.",
        ));
    }

    let mut random = Random(0x5eed);
    let uploaders = members().await?;
    let folders = folders(organization_id, &mut random).await?;
    assets(organization_id, &samples, &folders, &uploaders, &mut random).await?;
    presets(organization_id, &mut random).await?;
    share_links(organization_id, &folders, &uploaders, &mut random).await?;

    Ok(())
}

async fn members() -> laravel::Result<Vec<u64>> {
    User::factory().admin().count(3).create().await?;
    User::factory().editor().count(20).create().await?;
    User::factory().viewer().count(15).create().await?;

    User::query().pluck(User::id).await
}

struct SeededFolder {
    id: u64,
    year: Option<i16>,
}

/// Areas, each split by year (or by product line), then by project, some with working subfolders.
async fn folders(organization_id: u64, random: &mut Random) -> laravel::Result<Vec<SeededFolder>> {
    let mut seeded = Vec::new();

    for area in AREAS {
        let visibility = if matches!(area, "People" | "Archive") {
            Visibility::Private
        } else {
            Visibility::Public
        };
        let root = folder(organization_id, None, area, visibility, year_start(FIRST_YEAR)).await?;
        seeded.push(SeededFolder {
            id: root.id,
            year: None,
        });

        for year in FIRST_YEAR..=LAST_YEAR {
            let created = year_start(year);
            let parent = folder(organization_id, Some(root.id), &year.to_string(), visibility, created).await?;
            seeded.push(SeededFolder {
                id: parent.id,
                year: Some(year),
            });

            for project in random.several(&PROJECTS, 4..=12) {
                let project = folder(organization_id, Some(parent.id), project, visibility, created).await?;
                seeded.push(SeededFolder {
                    id: project.id,
                    year: Some(year),
                });

                if random.chance(40) {
                    for name in random.several(&SUBFOLDERS, 1..=4) {
                        let sub = folder(organization_id, Some(project.id), name, visibility, created).await?;
                        seeded.push(SeededFolder {
                            id: sub.id,
                            year: Some(year),
                        });
                    }
                }
            }
        }
    }

    Ok(seeded)
}

async fn folder(
    organization_id: u64,
    parent_id: Option<u64>,
    name: &str,
    visibility: Visibility,
    created_at: Timestamp,
) -> laravel::Result<Folder> {
    create!(Folder {
        organization_id,
        parent_id,
        name,
        visibility,
        created_at,
        updated_at: created_at
    })
    .await
}

async fn assets(
    organization_id: u64,
    samples: &[Asset],
    folders: &[SeededFolder],
    uploaders: &[u64],
    random: &mut Random,
) -> laravel::Result<()> {
    let first = year_start(FIRST_YEAR).as_second();
    let now = laravel::now().timestamp().as_second();

    for start in (0..ASSETS).step_by(BATCH) {
        let rows = (start..(start + BATCH).min(ASSETS))
            .map(|index| {
                let sample = random.pick(samples);
                let folder = (!random.chance(8)).then(|| random.pick(folders));
                let created = match folder.and_then(|folder| folder.year) {
                    Some(year) => {
                        random.between(year_start(year).as_second(), year_start(year + 1).as_second().min(now))
                    }
                    None => random.between(first, now),
                };
                let title = format!(
                    "{} {} {}",
                    random.pick(&ADJECTIVES),
                    random.pick(&SUBJECTS),
                    index % 97 + 1
                );
                let slug = title.to_lowercase().replace(' ', "-");
                let tags: Vec<String> = random
                    .several(&TAGS, 0..=4)
                    .into_iter()
                    .map(ToString::to_string)
                    .collect();

                row!(Asset {
                    organization_id,
                    public_id: format!("{slug}-{index:05}"),
                    folder_id: folder.map(|folder| folder.id),
                    storage_location_id: sample.storage_location_id,
                    uploaded_by: *random.pick(uploaders),
                    path: sample.path.clone(),
                    filename: format!("{slug}.{}", sample.extension),
                    alt_text: random.chance(60).then(|| sample.alt_text.clone()).flatten(),
                    description: random
                        .chance(20)
                        .then(|| format!("Shot for the {} project.", random.pick(&PROJECTS))),
                    tags: Json(tags),
                    kind: sample.kind,
                    mime_type: sample.mime_type.clone(),
                    extension: sample.extension.clone(),
                    size: sample.size,
                    checksum: sample.checksum.clone(),
                    width: sample.width,
                    height: sample.height,
                    dominant_color: sample.dominant_color.clone(),
                    metadata: sample.metadata.clone(),
                    analyzed_at: sample.analyzed_at,
                    deleted_at: random.chance(2).then(|| at(random.between(created, now))),
                    title,
                    created_at: at(created),
                    updated_at: at(created),
                })
            })
            .collect::<Vec<_>>();
        Asset::insert(rows).await?;
    }

    Ok(())
}

/// Every common use at every usual width, such as `card-480` or `hero-1920`.
async fn presets(organization_id: u64, random: &mut Random) -> laravel::Result<()> {
    let mut rows = Vec::new();
    for (name, ratio_width, ratio_height) in PRESET_USES {
        for width in PRESET_WIDTHS {
            let height = width * ratio_height / ratio_width;
            let format = random.pick(&["auto", "auto", "webp", "jpg"]);
            let mut transformation = format!("c_fill,w_{width},h_{height},f_{format}");
            if random.chance(20) {
                transformation.push_str(",q_80");
            }
            if random.chance(5) {
                transformation.push_str("/e_grayscale");
            }
            let transformation = Transformation::parse(&transformation)?.to_string();

            rows.push(row!(Preset {
                organization_id,
                name: format!("{name}-{width}"),
                transformation,
                description: format!("{} at {width}×{height}", capitalize(name)),
            }));
        }
    }
    Preset::insert(rows).await?;

    Ok(())
}

/// Links to assets and folders over the years: most still open, some expired, some protected by
/// the password `password`.
async fn share_links(
    organization_id: u64,
    folders: &[SeededFolder],
    uploaders: &[u64],
    random: &mut Random,
) -> laravel::Result<()> {
    let assets = Asset::query()
        .filter(Asset::organization_id.eq(organization_id) & Asset::is_active())
        .pluck(Asset::id)
        .await?;
    let first = year_start(FIRST_YEAR).as_second();
    let now = laravel::now().timestamp().as_second();
    let day = 24 * 3600;

    for start in (0..SHARE_LINKS).step_by(BATCH) {
        let rows = (start..(start + BATCH).min(SHARE_LINKS))
            .map(|_| {
                let created = random.between(first, now);
                let shares_folder = random.chance(20);
                let expires = match random.below(10) {
                    0..=4 => None,
                    5..=7 => Some(random.between(created + day, now - day)),
                    _ => Some(random.between(now + day, now + 60 * day)),
                };
                let views = if random.chance(30) { 0 } else { random.below(400) as u64 };

                row!(ShareLink {
                    organization_id,
                    token: ShareLink::generate_token(),
                    name: format!("For {}", random.pick(&CLIENTS)),
                    asset_id: (!shares_folder).then(|| *random.pick(&assets)),
                    folder_id: shares_folder.then(|| random.pick(folders).id),
                    created_by: *random.pick(uploaders),
                    allow_download: random.chance(70),
                    expires_at: expires.map(at),
                    view_count: views,
                    last_viewed_at: (views > 0).then(|| at(random.between(created, expires.unwrap_or(now).min(now)))),
                    created_at: at(created),
                    updated_at: at(created),
                })
            })
            .collect::<Vec<_>>();
        ShareLink::insert(rows).await?;
    }

    let protected = create!(ShareLink {
        organization_id,
        token: ShareLink::generate_token(),
        name: "For the auditors",
        folder_id: folders[0].id,
        password: "password",
    })
    .await?;
    let hash = db::query!("SELECT password FROM share_links WHERE id = {protected.id}")
        .scalar::<String>()
        .await?;
    db::query!("UPDATE share_links SET password = {hash} WHERE organization_id = {organization_id} AND id % 7 = 0")
        .update()
        .await?;

    Ok(())
}

fn year_start(year: i16) -> Timestamp {
    civil::date(year, 1, 1)
        .at(0, 0, 0, 0)
        .in_tz("UTC")
        .expect("UTC is a known time zone")
        .timestamp()
}

fn at(second: i64) -> Timestamp {
    Timestamp::from_second(second).expect("seeded times are within range")
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// A small repeatable generator (SplitMix64), so every run seeds the same library.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }

    fn between(&mut self, start: i64, end: i64) -> i64 {
        if end <= start {
            start
        } else {
            start + (self.next() % (end - start) as u64) as i64
        }
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    /// Distinct items, as many as a number drawn from `count`.
    fn several<'a, T>(&mut self, items: &'a [T], count: std::ops::RangeInclusive<usize>) -> Vec<&'a T> {
        let wanted = (*count.start() + self.below(count.end() - count.start() + 1)).min(items.len());
        let mut indexes: Vec<usize> = (0..items.len()).collect();
        for i in 0..wanted {
            let j = i + self.below(items.len() - i);
            indexes.swap(i, j);
        }
        indexes[..wanted].iter().map(|&index| &items[index]).collect()
    }
}
