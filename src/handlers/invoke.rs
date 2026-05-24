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
pub struct InvokeArgs {
    #[arg(short, long, required = true)]
    port: String,
    #[arg(short, long, default_value = "115200")]
    baud_rate: usize,
    #[arg(long, default_value = "0")]
    id: u16,
    #[arg(short, long, default_value = "0")]
    flags: u8,
    #[arg(short, long, required = true)]
    app: String,
    #[arg(short, long, default_value = "")]
    msg: Vec<u8>,
    #[arg(long)]
    path: Option<String>,
    #[arg(short, long, default_value = "1")]
    timeout: String,
    #[arg(short, long)]
    debug: bool,
}

impl InvokeArgs {
    pub fn new(port: String, app: String, msg: Vec<u8>, timeout: String) -> Self {
        Self {
            port,
            baud_rate: 115200,
            id: 0,
            flags: 0,
            app,
            msg,
            path: None,
            timeout,
            debug: false,
        }
    }
}

pub fn handle(args: InvokeArgs) -> Result<(), ()> {
    let stop_bits = StopBits::One;
    let data_bits = DataBits::Eight;
    let timeout = str::parse::<u64>(args.timeout.as_str()).unwrap();

    let builder = serialport::new(args.port.clone(), args.baud_rate as u32)
        .stop_bits(stop_bits)
        .data_bits(data_bits)
        .timeout(Duration::from_millis(timeout));

    let mut port = builder.open().unwrap_or_else(|e| {
        eprintln!("Failed to open \"{}\". Error: {}", args.port, e);
        ::std::process::exit(1);
    });

    let offset = MAX_PAYLOAD_LENGTH;
    let mut out = [0; MAX_BUFFER_LENGTH];
    let mut in_buf = [0; MAX_BUFFER_LENGTH];
    let mut payload = [0; MAX_PAYLOAD_LENGTH];

    let mut buf = Vec::new();
    let data = if let Some(path) = args.path {
        let mut file = File::open(PathBuf::from(path)).unwrap();
        file.read_to_end(&mut buf).unwrap();
        buf.as_slice()
    } else {
        &args.msg
    };
    let joined = [args.app.as_bytes(), &[b' '], data].concat();
    let chunks = joined.chunks(offset);
    let total = chunks.len();

    for (i, m) in chunks.enumerate() {
        let packet = Packet {
            version: PROTOCOL_VERSION,
            flags: Flags::empty().union(if i != total - 1 {
                Flags::FRAGMENTED.union(Flags::ACK_REQUIRED)
            } else {
                Flags::empty()
            }),
            packet_id: args.id + i as u16,
            src: 0,
            dst: 1,
            ttl: MAX_TTL,
            msg_type: Message::Invoke,
            payload: m,
        };

        // Encode and send the packet
        packet
            .encode(&mut out)
            .and_then(|size| {
                args.debug.then(|| println!("Sent: {:?}", &packet));
                // args.debug.then(|| println!("Sending: {:?}", &out[..size]));
                port.write(&out[..size])
                    .map_err(|_| spaceport::error::EncodeError::BufferTooSmall)
            })
            .unwrap();
        port.flush().unwrap();

        // Wait to receive some bytes
        sleep(Duration::from_millis(timeout + i as u64));

        // Read the reply
        match port.read(&mut in_buf) {
            Ok(_) => {}
            Err(e) => {
                println!("Error: {}", e.to_string());
                return Err(());
            }
        }

        let packet_count = in_buf.iter().filter(|b| **b == EOF || **b == SOF).count() / 2;
        for p in in_buf.split_inclusive(|b| *b == EOF).take(packet_count) {
            match Packet::decode(p, &mut payload) {
                Ok(packet) => {
                    if packet.flags.contains(Flags::ERROR) {
                        println!("Error: reply is error");
                        return Err(());
                    } else {
                        print!("Recv: {:?}", packet);
                        if let Ok(string) = String::from_utf8(packet.payload.to_vec()) {
                            println!(" {}", string);
                        } else {
                            println!();
                        }
                    }

                }
                Err(e) => {
                    println!("{:?} {:?}", e, p);
                    return Err(());
                },
            }
        }
    }
    Ok(())
}
