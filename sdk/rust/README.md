# open-dam-sdk

Builds and signs Open DAM delivery URLs, and parses the transformations they carry. It makes no
network calls. See [the SDKs' README](../README.md) for when a URL needs a signature, and how to run
the tests.

```rust
use open_dam_sdk::OpenDam;

let dam = OpenDam::new("https://dam.example.com");

// A public asset, transformed: https://dam.example.com/media/c_fill,w_400,h_300/hero-ab12cd.jpg
let url = dam.image_url("hero-ab12cd", "jpg", "c_fill,w_400,h_300");

// Signed with the organization's signing secret, and expiring, as private assets need.
let dam = dam.with_secret("…");
let url = dam.signed_image_url("hero-ab12cd", "jpg", "c_fill,w_400,h_300", Some(1_700_000_000));
```

`fetch_url` signs Dynamic Image Transformation URLs for a `FetchRequest`, and `MediaPath::parse` with
`OpenDam::verify` checks a signed path, as the server does.

Transformations parse into typed steps and write back in canonical form, so equivalent strings
give the same URL:

```rust
use open_dam_sdk::Transformation;

let transformation = Transformation::parse("w_400,h_300,c_fill/e_grayscale").unwrap();
assert_eq!(transformation.to_string(), "c_fill,w_400,h_300/e_grayscale");
```
