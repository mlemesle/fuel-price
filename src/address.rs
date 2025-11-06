use reqwest::Url;

pub fn search(query: &str) -> anyhow::Result<Address> {
    let url = Url::parse_with_params(
        "https://data.geopf.fr/geocodage/search",
        &[
            ("q", query),
            ("autocomplete", "1"),
            ("index", "address"),
            ("limit", "10"),
            ("returntruegeometry", "false"),
        ],
    )?;
    let resp = reqwest::blocking::get(url)?.json()?;

    Ok(resp)
}

#[derive(Debug, serde::Deserialize)]
pub struct Address {
    pub features: Vec<Feature>,
}

#[derive(Debug, serde::Deserialize)]
pub struct Feature {
    pub geometry: Geometry,
    pub properties: Properties,
}

impl std::fmt::Display for Feature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.properties.label)
    }
}

#[derive(Debug, serde::Deserialize)]
pub struct Geometry {
    pub coordinates: [f64; 2],
}

#[derive(Debug, serde::Deserialize)]
pub struct Properties {
    pub label: String,
}
