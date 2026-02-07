use std::{
    io::{self, Write},
    time::Duration,
};

use clap::Args;
use orbit_kernel::{RINGBUF_SIZE, RingbufType, message::Message, ringbuf::RingBuf};
use serialport::{DataBits, StopBits};

#[derive(Args, Debug)]
pub struct InvokeArgs {
    #[arg(short, long, required = true)]
    port: String,
    #[arg(short, long, default_value = "115200")]
    baud_rate: usize,
    #[arg(short, long, required = true)]
    app: String,
    #[arg(short, long, default_value = "")]
    msgs: Vec<Vec<u8>>,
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

    let mut rb: RingBuf<RINGBUF_SIZE, RingbufType> = RingBuf::default();

    println!(
        "Invoke {} {:?}",
        args.app,
        args.msgs
            .iter()
            .map(|v| String::from_utf8(v.clone()).unwrap())
            .collect::<Vec<String>>()
    );
    for msg in args.msgs {
        println!();

        rb.push(Message::Invoke as u8);
        args.app.chars().for_each(|ch| rb.push(ch as u8));
        rb.push(' ' as u8);
        msg.iter().for_each(|b| rb.push(*b));
        rb.fill();

        if args.debug {
            println!("Send: {:3?}", rb.buf);
        }

        port.write_all(&rb.buf).unwrap();

        rb.flush();

        // sleep(Duration::from_millis(wait));

        // let mut buf = [0; 32];
        let mut rc: RingBuf<RINGBUF_SIZE, RingbufType> = RingBuf::default();
        match port.read_exact(&mut rc.buf) {
            Ok(()) => {
                println!("Recv: {:3?}", rc.buf);
            }
            Err(e) => {
                println!("Error {:?}", e)
            }
        }
        io::stdout().flush().unwrap();
    }
}
