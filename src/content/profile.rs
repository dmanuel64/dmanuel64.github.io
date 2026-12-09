use std::sync::LazyLock;

use serde::Deserialize;

pub static PROFILE: LazyLock<Profile> = LazyLock::new(|| {
    toml::from_str(include_str!("../../content/profile.toml")).expect("TOML to parse correctly")
});

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub title: String,
    pub email: String,
    pub bio: String,

    #[serde(default)]
    pub education: Vec<Education>,
    #[serde(default)]
    pub experience: Vec<Experience>,
    #[serde(default, rename = "certification")]
    pub certifications: Vec<Certification>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Education {
    pub degree: String,
    pub school: String,
    pub year: u16,
    pub note: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Experience {
    pub role: String,
    pub org: String,
    pub start: String,
    pub end: Option<String>,
    #[serde(default)]
    pub bullets: Vec<String>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Certification {
    pub name: String,
    pub issuer: String,
}