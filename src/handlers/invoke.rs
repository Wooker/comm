use std::{io::Write, thread::sleep, time::Duration};

use clap::Args;
use serialport::{DataBits, StopBits};
use spaceport::{
    constants::{EOF, MAX_TTL, PROTOCOL_VERSION},
    message::Message,
    packet::Packet,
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
    msg: Vec<String>,
    #[arg(short, long, default_value = "1")]
    timeout: String,
    #[arg(short, long)]
    debug: bool,
}

pub fn handle(args: InvokeArgs) {
    let stop_bits = StopBits::One;
    let data_bits = DataBits::Eight;

    let builder = serialport::new(args.port.clone(), args.baud_rate as u32)
        .stop_bits(stop_bits)
        .data_bits(data_bits)
        .timeout(Duration::from_millis(
            str::parse::<u64>(args.timeout.as_str()).unwrap(),
        ));

    let mut port = builder.open().unwrap_or_else(|e| {
        eprintln!("Failed to open \"{}\". Error: {}", args.port, e);
        ::std::process::exit(1);
    });

    let mut payload = [0; 1024];
    let app_len = args.app.len();
    payload[..app_len].copy_from_slice(args.app.as_bytes());
    payload[app_len] = b' ';
    let mut count = app_len + 1;
    for m in args.msg {
        let msg_len = m.len();
        payload[count..count + msg_len].copy_from_slice(m.as_bytes());
        count += msg_len;
    }

    let mut out = [0; 4096];
    let packet = Packet {
        version: PROTOCOL_VERSION,
        flags: Flags::from_bits(args.flags).unwrap(),
        packet_id: args.id,
        src: 0,
        dst: 1,
        ttl: MAX_TTL,
        msg_type: Message::Invoke,
        payload: &payload[..(app_len + 1 + count)],
    };
    let size = packet.encode(&mut out).unwrap();
    port.write_all(&out[..size]).unwrap();
    port.flush().unwrap();

    let mut in_buf = [0; 256];
    let mut payload = [0; 256];
    sleep(Duration::from_millis(
        str::parse::<u64>(args.timeout.as_str()).unwrap(),
    ));

    let mut res = port.read(&mut in_buf);
    while let Err(e) = res {
        println!("{:?}", e);
        res = port.read(&mut in_buf);
    }

    let packet_count = in_buf.iter().filter(|b| **b == EOF).count();
    for p in in_buf.split_inclusive(|b| *b == EOF).take(packet_count) {
        match Packet::decode(p, &mut payload) {
            Ok(packet) => println!("{:?}", packet),
            Err(e) => println!("{:?}, {:?}", e, p),
        }
    }
}
