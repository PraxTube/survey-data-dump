use std::fs::File;
use std::io::Write;

use urlencoding::decode;
use warp::{http::Method, Filter};

const FILE_PATH: &str = "./survey-data-dump.txt";

#[tokio::main]
async fn main() {
    let cors = warp::cors().allow_any_origin().allow_method(Method::POST);
    let request = warp::post()
        .and(warp::path("survey-data-dump"))
        .and(warp::body::bytes())
        .map(|payload: bytes::Bytes| {
            let Ok(raw_data) = String::from_utf8(payload.to_vec()) else {
                return "HTTP/1.1 400 Bad Request\r\n\r\nInvalid UTF-8 in body".to_string();
            };
            handle_data(raw_data)
        })
        .with(cors);

    warp::serve(request).run(([127, 0, 0, 1], 3436)).await
}

fn handle_data(raw_data: String) -> String {
    let Ok(data) = decode(&raw_data) else {
        println!(
            "err: failed to decode survey data (payload) from HTTP encoding: {}",
            raw_data,
        );
        return "HTTP/1.1 400 Bad Request\r\n\r\nFailed to decode payload".to_string();
    };

    println!("received data: {}", data);

    add_data(&data);
    "HTTP/1.1 200 OK\r\n\r\nData received successfully".to_string()
}

fn add_data(data: &str) {
    let Ok(mut file) = File::options().append(true).create(true).open(FILE_PATH) else {
        println!("err: failed to open csv file to append data to");
        return;
    };

    if file.write_all(format!("{}\n", data).as_bytes()).is_err() {
        println!("err: failed to write survey data to output file");
        return;
    }
}
