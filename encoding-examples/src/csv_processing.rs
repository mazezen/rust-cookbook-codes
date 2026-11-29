// use csv::Error;

// fn main() -> Result<(), Error> {
//     let csv = "year,make,model,description
//         1948,Porsche,356,Luxury sports car
//         1967,Ford,Mustang fastback 1967,American car";

//     let mut reader = csv::Reader::from_reader(csv.as_bytes());
//     for record in reader.records() {
//         let record = record?;
//         println!(
//             "In {}, {} built the {} model. It is a {}.",
//             &record[0], &record[1], &record[2], &record[3]
//         );
//     }

//     Ok(())
// }

// use std::println;

// use serde::Deserialize;
// #[derive(Deserialize)]
// struct Record {
//     year: u16,
//     make: String,
//     model: String,
//     description: String,
// }

// fn main() -> Result<(), csv::Error> {
//     let csv = "year,make,model,description
// 1948,Porsche,356,Luxury sports car
// 1967,Ford,Mustang fastback 1967,American car";

//     let mut reader = csv::Reader::from_reader(csv.as_bytes());

//     for record in reader.deserialize() {
//         let record: Record = record?;
//         println!(
//             "In {}, {} built the {} model. It is a {}.",
//             record.year, record.make, record.model, record.description
//         );
//     }

//     Ok(())
// }

use std::println;

use csv::Error;
use serde::Deserialize;
#[derive(Debug, Deserialize)]
struct Record {
    name: String,
    place: String,
    #[serde(deserialize_with = "csv::invalid_option")]
    id: Option<u64>,
}

use csv::ReaderBuilder;

fn main() -> Result<(), Error> {
    let data = "name\tplace\tid\n\
        Mark\tMelbourne\t46\n\
        Ashley\tZurich\t92";

    let mut reader = ReaderBuilder::new()
        .delimiter(b'\t')
        .from_reader(data.as_bytes());
    for result in reader.deserialize::<Record>() {
        println!("{:?}", result);
    }
    Ok(())
}
