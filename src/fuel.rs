#[derive(Debug, serde::Deserialize)]
pub struct Station {
    pub id: usize,
    #[serde(rename = "adresse")]
    pub address: String,
    #[serde(rename = "cp")]
    pub postal_code: String,
    #[serde(rename = "ville")]
    pub city: Option<String>,
    #[serde(rename = "carburants_disponibles")]
    pub available_fuels: Option<Vec<Fuel>>,
    #[serde(rename = "carburants_indisponibles")]
    pub unavailable_fuels: Option<Vec<Fuel>>,
    #[serde(flatten)]
    pub prices: Prices,
    pub geom: Geom,
    #[serde(skip)]
    pub distance_from_user_point: f64,
}

#[derive(Debug, serde::Deserialize)]
pub enum Fuel {
    #[serde(rename = "Gazole")]
    Diesel,
    #[serde(rename = "SP95")]
    Sp95,
    #[serde(rename = "E85")]
    E85,
    #[serde(rename = "GPLc")]
    Gplc,
    #[serde(rename = "E10")]
    E10,
    #[serde(rename = "SP98")]
    Sp98,
}

#[derive(Debug, serde::Deserialize)]
pub struct Prices {
    #[serde(rename = "gazole_prix")]
    pub diesel: Option<f32>,
    #[serde(rename = "sp95_prix")]
    pub sp95: Option<f32>,
    #[serde(rename = "e85_prix")]
    pub e85: Option<f32>,
    #[serde(rename = "gplc_prix")]
    pub gplc: Option<f32>,
    #[serde(rename = "e10_prix")]
    pub e10: Option<f32>,
    #[serde(rename = "sp98_prix")]
    pub sp98: Option<f32>,
}

#[derive(Debug, serde::Deserialize)]
pub struct Geom {
    pub lon: f64,
    pub lat: f64,
}
