use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::sync::mpsc;

use thr10::{
    codec::{
        command::detect_dump,
        dump::{state_from_dump, state_to_dump},
        text::{state_from_text, state_to_text},
    },
    io::{find_thr_input, find_thr_output, list_input_port_names, list_output_port_names, MidiPort},
    ops::device::{read_one_dump, rename_current, request_settings, send_state, start_monitor, MonitorEvent},
    protocol::constants::SYSEX_PAYLOAD_SIZE,
};

#[derive(Parser)]
#[command(name = "thr10", about = "Control a Yamaha THR10 guitar amp via MIDI SysEx")]
struct Cli {
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Monitor live MIDI changes from the amp
    #[command(alias = "monitor-thr")]
    Monitor {
        /// MIDI port name substring (default: auto-detect "THR")
        port: Option<String>,
    },

    /// Request and print the current amp settings
    #[command(alias = "view-current")]
    View {
        /// MIDI port name substring (default: auto-detect "THR")
        port: Option<String>,
    },

    /// Send one or more text config files to the amp
    #[command(alias = "write-config")]
    Write {
        /// MIDI port name substring (default: auto-detect "THR")
        #[arg(long, short)]
        port: Option<String>,
        #[arg(required = true)]
        config_files: Vec<PathBuf>,
    },

    /// Decode SysEx dump file(s) to readable text (no device needed)
    #[command(alias = "dump-files")]
    Dump {
        #[arg(required = true)]
        input_files: Vec<PathBuf>,
    },

    /// Save settings dumps as preset files are selected on the amp
    #[command(alias = "save-dumped")]
    SaveDumps {
        /// MIDI port name substring (default: auto-detect "THR")
        port: Option<String>,
        /// Output filename prefix (files saved as 0_prefix, 1_prefix, …)
        postfix: String,
    },

    /// Rename the current preset on the amp
    #[command(alias = "change-name")]
    Rename {
        /// MIDI port name substring (default: auto-detect "THR")
        port: Option<String>,
        name: String,
    },
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<(), thr10::Error> {
    let verbose = cli.verbose;

    match cli.command {
        Command::Monitor { port } => {
            let name = port.as_deref();
            if verbose { eprintln!("Looking for MIDI input port matching {:?} ...", name.unwrap_or("THR")); }
            let in_port = open_input(name)?;
            let (tx, rx) = mpsc::channel();
            let _handle = start_monitor(Box::new(in_port), tx);

            let mut last_notice = std::time::Instant::now();
            let mut seen_heartbeat = false;

            loop {
                match rx.recv_timeout(std::time::Duration::from_millis(300)) {
                    Ok(MonitorEvent::Heartbeat(model)) => {
                        if !seen_heartbeat {
                            println!("Connected: {model}");
                            seen_heartbeat = true;
                        }
                    }
                    Ok(MonitorEvent::Dump(state)) => {
                        println!("--- Settings dump ---");
                        for line in state_to_text(&state) { println!("{line}"); }
                    }
                    Ok(MonitorEvent::Command(cmd)) => {
                        match &cmd.value {
                            Some(v) => println!("{}: {} {}", cmd.section, cmd.name, v),
                            None    => println!("{}: {}", cmd.section, cmd.name),
                        }
                        last_notice = std::time::Instant::now();
                    }
                    Ok(MonitorEvent::Unrecognized(bytes)) => {
                        if verbose {
                            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ");
                            println!("Unrecognized: {hex}");
                        }
                        last_notice = std::time::Instant::now();
                    }
                    Ok(MonitorEvent::DeviceDisconnected) => {
                        eprintln!("Device disconnected.");
                        break;
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        if last_notice.elapsed() >= std::time::Duration::from_secs(5) {
                            eprintln!("Waiting for MIDI data...");
                            last_notice = std::time::Instant::now();
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        }

        Command::View { port } => {
            let name = port.as_deref();
            let mut in_port  = open_input(name)?;
            let mut out_port = open_output(name)?;
            request_settings(&mut out_port)?;
            let state = read_one_dump(&mut in_port)?;
            for line in state_to_text(&state) { println!("{line}"); }
        }

        Command::Write { port, config_files } => {
            let mut out_port = open_output(port.as_deref())?;
            for path in &config_files {
                if verbose { eprintln!("Writing {}", path.display()); }
                let text = std::fs::read_to_string(path)?;
                let state = state_from_text(text.lines())?;
                send_state(&mut out_port, &state)?;
            }
        }

        Command::Dump { input_files } => {
            for path in &input_files {
                let data = std::fs::read(path)?;
                let payload: [u8; SYSEX_PAYLOAD_SIZE] = if data.len() == SYSEX_PAYLOAD_SIZE {
                    data.try_into().unwrap()
                } else if let Some(d) = detect_dump(&data) {
                    d.payload.try_into().map_err(|_| thr10::Error::InvalidDumpSize {
                        expected: SYSEX_PAYLOAD_SIZE,
                        got: data.len(),
                    })?
                } else {
                    eprintln!("No valid THR SysEx found in {}", path.display());
                    continue;
                };
                let state = state_from_dump(&payload)?;
                println!("# {}", path.display());
                for line in state_to_text(&state) { println!("{line}"); }
            }
        }

        Command::SaveDumps { port, postfix } => {
            let name = port.as_deref();
            let mut in_port  = open_input(name)?;
            let mut out_port = open_output(name)?;
            request_settings(&mut out_port)?;

            let mut count = 0usize;
            loop {
                match read_one_dump(&mut in_port) {
                    Ok(state) => {
                        let filename = format!("{count}_{postfix}");
                        std::fs::write(&filename, state_to_dump(&state))?;
                        println!("Saved {filename}");
                        if verbose {
                            for line in state_to_text(&state) { println!("  {line}"); }
                        }
                        count += 1;
                    }
                    Err(thr10::Error::DeviceDisconnected) => {
                        eprintln!("Device disconnected after {count} dump(s).");
                        break;
                    }
                    Err(e) => return Err(e),
                }
            }
        }

        Command::Rename { port, name } => {
            let hint = port.as_deref();
            let mut in_port  = open_input(hint)?;
            let mut out_port = open_output(hint)?;
            rename_current(&mut in_port, &mut out_port, &name)?;
            println!("Renamed to {name:?}");
        }
    }

    Ok(())
}

// ── Port helpers with diagnostics ─────────────────────────────────────────────

fn open_input(name_hint: Option<&str>) -> Result<impl MidiPort, thr10::Error> {
    find_thr_input(name_hint).map_err(|e| {
        print_port_diagnostic("input", name_hint);
        e
    })
}

fn open_output(name_hint: Option<&str>) -> Result<impl MidiPort, thr10::Error> {
    find_thr_output(name_hint).map_err(|e| {
        print_port_diagnostic("output", name_hint);
        e
    })
}

fn print_port_diagnostic(direction: &str, name_hint: Option<&str>) {
    let needle = name_hint.unwrap_or("THR");
    eprintln!("Could not find a MIDI {direction} port matching {needle:?}.");

    let names = match direction {
        "input"  => list_input_port_names(),
        _        => list_output_port_names(),
    };

    match names {
        Ok(ref ports) if ports.is_empty() => {
            eprintln!("No MIDI {direction} ports found on this system.");
            print_system_hint();
        }
        Ok(ports) => {
            eprintln!("Available MIDI {direction} ports:");
            for name in &ports { eprintln!("  - {name}"); }
            eprintln!("Pass the port name (or a substring) as an argument to select one.");
        }
        Err(_) => {}
    }
}

fn print_system_hint() {
    #[cfg(target_os = "linux")]
    if let Some(hint) = thr10::io::pipewire_alsa_hint() {
        eprintln!("\nHint: {hint}");
    }

    #[cfg(target_os = "macos")]
    eprintln!(
        "\nMake sure the THR10 is connected via USB and recognized by macOS.\n\
         Check Audio MIDI Setup (Applications > Utilities) to see if it appears."
    );
}
