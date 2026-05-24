use std::{
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::exit,
    thread::sleep,
    time::Duration,
};

use clap::Args;
use serialport::{DataBits, StopBits};
use spaceport::{
    constants::{EOF, MAX_TTL, PROTOCOL_VERSION, SOF},
    message::Message,
    packet::{MAX_BUFFER_LENGTH, MAX_PAYLOAD_LENGTH, Packet},
    types::Flags,
};

#[derive(Args, Debug)]
pub struct ListenArgs {
    #[arg(short, long, required = true)]
    port: String,
    #[arg(short, long, default_value = "115200")]
    baud_rate: usize,
}

impl ListenArgs {
    pub fn new(port: String) -> Self {
        Self {
            port,
            baud_rate: 115200,
        }
    }
}

pub fn handle<'h>(args: ListenArgs) {
    loop {
        let mut payload = [0; MAX_PAYLOAD_LENGTH];
        if let Some(message) = read(&args) {
            match Packet::decode(&message, &mut payload) {
                Ok(packet) => {
                    print!("{:?}", packet,);
                    if let Ok(msg) = String::from_utf8(packet.payload.to_vec()) {
                        println!("{}", msg);
                    } else {
                        println!();
                    }
                }
                Err(e) => {
                    eprintln!("{:?}", e)
                }
            }
        }
    }
}

pub fn read<'h>(args: &ListenArgs) -> Option<Vec<u8>> {
    let stop_bits = StopBits::One;
    let data_bits = DataBits::Eight;

    let builder = serialport::new(args.port.clone(), args.baud_rate as u32)
        .stop_bits(stop_bits)
        .data_bits(data_bits)
        .timeout(Duration::from_millis(50));

    let mut port = builder.open().unwrap_or_else(|e| {
        eprintln!("Failed to open \"{}\". Error: {}", args.port, e);
        ::std::process::exit(1);
    });

    // Read the portt
    let mut in_buf = [0; MAX_BUFFER_LENGTH];
    let mut count = 0;

    while !(in_buf.contains(&SOF) && in_buf.contains(&EOF)) {
        // println!("{:?}", in_buf);
        match port.read(&mut in_buf[count..]) {
            Ok(size) if size > 0 => count += size,
            Ok(_) => {
                port.clear(serialport::ClearBuffer::Input).unwrap();
                continue;
            }
            // Err(e) => println!("{:?}", e),
            Err(_) => continue,
        }
    }

    let sof = in_buf
        .iter()
        .enumerate()
        .find(|(_, b)| **b == SOF)
        .unwrap()
        .0;
    let eof = in_buf
        .iter()
        .enumerate()
        .find(|(_, b)| **b == EOF)
        .unwrap()
        .0;

    let vec = in_buf.into_iter().collect::<Vec<u8>>();
    match vec.get(sof..eof + 1) {
        Some(message) => {
            println!("Message: {:?}", message);
            Some(message.to_vec())
        }
        None => None,
    }
}
