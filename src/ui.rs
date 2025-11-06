use std::{
    fs::File,
    io::{self, BufReader, Write},
    sync::mpsc,
    thread,
    time::Duration,
};

use anyhow::anyhow;
use geo::{Distance, Geodesic, Point};

use crate::{
    address::{self, Feature},
    fuel::Station,
};

pub fn ui() -> anyhow::Result<()> {
    let mut state = State::Start;

    loop {
        match state {
            State::Start => {
                let input_address = inquire::prompt_text("Bonjour, veuillez entrer une adresse :")?;
                let mut address = address::search(&input_address)?;

                match address.features.len() {
                    0 => println!("Adresse non répertoriée."),
                    1 => state = State::ConfirmAddress(address.features.remove(0)),
                    _ => state = State::SelectAddress(address.features),
                }
            }
            State::SelectAddress(features) => {
                let selected_feature =
                    inquire::Select::new("Veuillez choisir l'adresse", features).prompt()?;
                state = State::ConfirmAddress(selected_feature);
            }
            State::ConfirmAddress(feature) => {
                if confirmation(format!(
                    "Veuillez confirmer qu'il s'agisse bien de votre adresse : {}",
                    feature.properties.label
                ))? {
                    println!("Addresse trouvée !");
                    state = State::UserPoint(Point::new(
                        feature.geometry.coordinates[0],
                        feature.geometry.coordinates[1],
                    ));
                } else {
                    state = State::Start;
                }
            }
            State::UserPoint(user_point) => {
                let (tx, handle) = loading_print("Recherche des stations");
                let file = File::open("./latest-fuel-price.json")?;
                let buf_reader = BufReader::new(file);
                let mut stations: Vec<Station> = serde_json::from_reader(buf_reader)?;
                tx.send(())?;
                handle
                    .join()
                    .map_err(|_| anyhow!(""))?
                    .map_err(|_| anyhow!(""))?;

                let (tx, handle) = loading_print("Calcul des distances géodésiques");
                stations.iter_mut().for_each(|station| {
                    station.distance_from_user_point = Geodesic
                        .distance(user_point, Point::new(station.geom.lon, station.geom.lat))
                });
                tx.send(())?;
                handle
                    .join()
                    .map_err(|_| anyhow!(""))?
                    .map_err(|_| anyhow!(""))?;

                state = State::StationsRanking(stations);
            }
            State::StationsRanking(mut stations) => {
                let (tx, handle) = loading_print("Tri des stations");
                stations.sort_by(|station_left, station_right| {
                    station_left
                        .distance_from_user_point
                        .total_cmp(&station_right.distance_from_user_point)
                });
                stations.truncate(10);
                tx.send(())?;
                handle
                    .join()
                    .map_err(|_| anyhow!(""))?
                    .map_err(|_| anyhow!(""))?;

                state = State::DisplayResult(stations);
            }
            State::DisplayResult(stations) => {
                for station in stations {
                    println!(
                        "{}, {} {} => {:.2}km",
                        station.address,
                        station.postal_code,
                        station.city.unwrap_or_default(),
                        station.distance_from_user_point / 1000.
                    );
                    println!(
                        "Gasoil: {:.2} | SP95: {:.2} | SP98: {:.2} | E10: {:.2} | E85: {:.2} | Gplc: {:.2}",
                        station.prices.diesel.unwrap_or_default(),
                        station.prices.sp95.unwrap_or_default(),
                        station.prices.sp98.unwrap_or_default(),
                        station.prices.e10.unwrap_or_default(),
                        station.prices.e85.unwrap_or_default(),
                        station.prices.gplc.unwrap_or_default()
                    );
                }
                return Ok(());
            }
        }
    }
}

enum State {
    Start,
    SelectAddress(Vec<Feature>),
    ConfirmAddress(Feature),
    UserPoint(Point),
    StationsRanking(Vec<Station>),
    DisplayResult(Vec<Station>),
}

fn confirmation(msg: impl AsRef<str>) -> anyhow::Result<bool> {
    let ans = inquire::Confirm::new(msg.as_ref())
        .with_default(false)
        .with_help_message("(o)ui | (n)on")
        .with_parser(&|s| match s {
            "o" | "oui" => Ok(true),
            "n" | "non" => Ok(false),
            _ => Err(()),
        })
        .with_formatter(&|ans| match ans {
            true => String::from("Oui"),
            false => String::from("Non"),
        })
        .with_error_message("Répondez avec 'o', 'oui', 'n' ou 'non'")
        .prompt()?;

    Ok(ans)
}

fn loading_print(msg: &'static str) -> (mpsc::SyncSender<()>, thread::JoinHandle<Result<(), ()>>) {
    let (tx, rx) = mpsc::sync_channel(1);
    let handle = thread::spawn(move || {
        print!("{msg}");
        io::stdout().flush().map_err(|_| ())?;

        loop {
            match rx.try_recv() {
                Ok(()) => {
                    println!();
                    return Ok(());
                }
                Err(mpsc::TryRecvError::Empty) => {
                    print!(".");
                    io::stdout().flush().map_err(|_| ())?;
                    thread::sleep(Duration::from_millis(100));
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err(());
                }
            }
        }
    });

    (tx, handle)
}
