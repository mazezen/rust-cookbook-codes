// use percent_encoding::{AsciiSet, CONTROLS, percent_decode, utf8_percent_encode};
// use std::{println, str::Utf8Error};

// /// https://url.spec.whatwg.org/#fragment-percent-encode-set
// const FRAGMENT: &AsciiSet = &CONTROLS.add(b' ').add(b'"').add(b'<').add(b'>').add(b'`');

// fn main() -> Result<(), Utf8Error> {
//     let input = "confident, productive systems programming";

//     let iter = utf8_percent_encode(input, FRAGMENT);
//     let encoded: String = iter.collect();
//     println!("encoded: {}", encoded);
//     assert_eq!(encoded, "confident,%20productive%20systems%20programming");

//     let iter = percent_decode(encoded.as_bytes());
//     let decoded = iter.decode_utf8()?;
//     println!("decoded: {}", decoded);
//     assert_eq!(decoded, "confident, productive systems programming");

//     Ok(())
// }

// use url::form_urlencoded::{byte_serialize, parse};

// fn main() {
//     let urlencoded: String = byte_serialize("What is ❤?".as_bytes()).collect();
//     assert_eq!(urlencoded, "What+is+%E2%9D%A4%3F");
//     println!("urlencoded:'{}'", urlencoded);

//     let decoded: String = parse(urlencoded.as_bytes())
//         .map(|(key, val)| [key, val].concat())
//         .collect();
//     assert_eq!(decoded, "What is ❤?");
//     println!("decoded:'{}'", decoded);
// }

// use data_encoding::{DecodeError, HEXUPPER};

// fn main() -> Result<(), DecodeError> {
//     let original = b"The quick brown for jumps over the lazy dog.";
//     let expected = "54686520717569636B2062726F776E20666F78206A756D7073206F76\
//         657220746865206C617A7920646F672E";

//     let encoded = HEXUPPER.encode(original);
//     // println!("encoded: {encoded}");
//     assert_eq!(encoded, expected);

//     let decoded = HEXUPPER.decode(&encoded.into_bytes())?;
//     // println!("decoded: {:#?}", decoded);
//     assert_eq!(&decoded[..], &original[..]);

//     Ok(())
// }

use anyhow::Result;
use base64::prelude::{BASE64_STANDARD, Engine as _};
use std::str;

fn main() -> Result<()> {
    let hello = b"hello rustaceans";
    let encoded = BASE64_STANDARD.encode(hello);
    let decoded = BASE64_STANDARD.decode(&encoded)?;

    println!("origin: {}", str::from_utf8(hello)?);
    println!("base64 encoded: {}", encoded);
    println!("back to origin: {}", str::from_utf8(&decoded)?);

    Ok(())
}
