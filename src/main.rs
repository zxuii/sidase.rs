use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, BufWriter};
// use std::path::Path;
use std::env;

type SiResult<T> = Result<T, Box<dyn std::error::Error>>;

struct Database<T: Serialize + DeserializeOwned> {
    path: String,
    data: T,
}

impl<T: Serialize + DeserializeOwned> Database<T> {
    fn new(path: Option<String>, data: T) -> Self {
        let path = if path.is_none() {
            format!("{}/default_sidase.bin", env::var("USERPROFILE").unwrap())
        } else {
            path.unwrap()
        };
        Self { path, data }
    }

    fn save(&self) -> SiResult<()> {
        let file = File::create(&self.path)?;
        let writer = BufWriter::new(file);

        bincode::serialize_into(writer, &self.data)?;

        Ok(())
    }
}

fn read_data<T: DeserializeOwned>(path: String) -> SiResult<T> {
    let file = File::open(&path)?;
    let reader = BufReader::new(file);

    let data: T = bincode::deserialize_from(reader)?;

    Ok(data)
}

#[derive(Serialize, Deserialize, Debug)]
struct Data {
    orangs: Vec<Orang>,
    kelas: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Orang {
    nama: String,
    umur: u16,
}

const PATH: &str = "data.bin";

fn main() -> SiResult<()> {
    // let data = Data {
    //     orangs: vec![Orang {
    //         nama: "John".to_string(),
    //         umur: 20,
    //     }],
    //     kelas: "10-A RPL".to_string(),
    // };

    // let database = Database::new(Some(PATH.to_string()), data);
    // database.save()?;
    let data_didapatkan: Data = read_data(PATH.to_string())?;
    println!("lama: {:?}", data_didapatkan);
    let mut database_baru = Database::new(Some(PATH.to_string()), data_didapatkan);
    database_baru.data.orangs.push(Orang {
        nama: "Alice".to_string(),
        umur: 24,
    });
    database_baru.save()?;

    let data_barulagi_didapatkan: Data = read_data(PATH.to_string())?;
    println!("baru: {:?}", data_barulagi_didapatkan);
    Ok(())
}
