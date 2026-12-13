# open-dam-sdk

Builds and signs Open DAM delivery URLs, and parses the transformations they carry. It makes no
network calls.

```rust
use open_dam_sdk::OpenDam;

let dam = OpenDam::new("https://dam.example.com");

// A public asset, transformed: https://dam.example.com/media/c_fill,w_400,h_300/hero-ab12cd.jpg
let url = dam.image_url("hero-ab12cd", "jpg", "c_fill,w_400,h_300");

// Private assets, and transformations when the organization requires it, need a signature.
let dam = dam.with_secret("…");
let url = dam.signed_image_url("hero-ab12cd", "jpg", "c_fill,w_400,h_300", Some(1_700_000_000));
```

Transformations parse into typed steps and write back in canonical form, so equivalent strings
give the same URL:

```rust
use open_dam_sdk::Transformation;

let transformation = Transformation::parse("w_400,h_300,c_fill/e_grayscale").unwrap();
assert_eq!(transformation.to_string(), "c_fill,w_400,h_300/e_grayscale");
```

Run its tests with `cargo test -p open-dam-sdk`.
