use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use anyhow::Result;
 
const DATA_FILE : &str = "data.json";
 
const API_QUERY : &str = "https://api.openf1.org/v1/car_data?driver_number=55&session_key=9159";
 
#[derive(Serialize, Deserialize)]
struct CarData {
    brake : u32,
    date: DateTime<Utc>,
    driver_number: u32,
    drs: u8,
    meeting_key: u32,
    n_gear: u8,
    rpm: u32,
    session_key: u32,
    speed: u32,
    throttle: u8
}
 
fn fetch_car_data(url: &str, data_file : &str) -> Result<()> {
    let data = reqwest::blocking::get(url)?.text()?;
    let car_data : Vec<CarData> = serde_json::from_str(&data)?;
    let writer = BufWriter::new(File::create(data_file)?);
    serde_json::to_writer(writer, &car_data)?;
    Ok(())
}
 
fn load_car_data_from_file(data_file : &str) -> Result<Vec<CarData>> {
    let car_data : Vec<CarData> = serde_json::from_reader(BufReader::new(File::open(data_file)?))?;
    Ok(car_data)
}
 
fn check_if_data_exists(data_file : &str) -> bool {
    Path::new(data_file).exists()
}

fn average(cars: &[CarData], date: DateTime<Utc>) -> f64 {
    cars.iter()
        .filter(|car| car.date == date)
        .map(|car| car.speed as f64)
        .sum::<f64>() / cars.iter().filter(|car| car.date == date).count() as f64
}

fn max_rpm(cars: &[CarData]) -> Option<(u32, DateTime<Utc>)> {
    cars.iter()
        .max_by_key(|car| car.rpm)
        .map(|car| (car.rpm, car.date))
}

fn main() -> Result<()> {
 
    if !check_if_data_exists(DATA_FILE) {
        fetch_car_data(API_QUERY, DATA_FILE)?;
    }
 
    let car_data = load_car_data_from_file(DATA_FILE).unwrap();
 
    Ok(())
}
 