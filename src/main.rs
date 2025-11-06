use std::{collections::HashMap, fs::File, io::BufReader};

use geo::{Distance, Geodesic, Point};

use crate::fuel::Station;

mod address;
mod fuel;
mod ui;

fn main() -> anyhow::Result<()> {
    ui::ui()?;
    // let input_address = inquire::prompt_text("Bonjour, veuillez entrer une adresse : ")?;
    // let address = address::search(&input_address)?;

    // let user_point = address
    //     .features
    //     .first()
    //     .map(|feature| {
    //         Point::new(
    //             feature.geometry.coordinates[0],
    //             feature.geometry.coordinates[1],
    //         )
    //     })
    //     .ok_or_else(|| anyhow::anyhow!("No address found !"))?;

    // let file = File::open("./latest-fuel-price.json")?;
    // let buf_reader = BufReader::new(file);
    // let mut stations: Vec<Station> = serde_json::from_reader(buf_reader)?;

    // stations.iter_mut().for_each(|station| {
    //     station.distance_from_user_point =
    //         Geodesic.distance(user_point, Point::new(station.geom.lon, station.geom.lat))
    // });

    // stations.sort_by(|station_left, station_right| {
    //     station_left
    //         .distance_from_user_point
    //         .total_cmp(&station_right.distance_from_user_point)
    // });

    // for station in &stations[0..10] {
    //     println!(
    //         "{}, {} {} -> geodesic distance {:.3}km",
    //         station.address,
    //         station.postal_code,
    //         station.city.as_deref().unwrap_or(""),
    //         station.distance_from_user_point / 1000.0
    //     );
    // }

    Ok(())
}
