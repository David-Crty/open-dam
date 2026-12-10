use laravel::config::Section;

/// The S3 service in `compose.yaml`, which the development seeder adds as a storage location.
#[derive(Debug, Clone, Section)]
pub struct ComposeS3 {
    #[env("FORWARD_S3_PORT", default = 9000)]
    pub port: u16,
    #[env("S3_ACCESS_KEY", default = "open-dam")]
    pub access_key: String,
    #[env("S3_SECRET_KEY", default = "open-dam-secret")]
    pub secret_key: String,
    #[env("S3_BUCKET", default = "open-dam")]
    pub bucket: String,
}
