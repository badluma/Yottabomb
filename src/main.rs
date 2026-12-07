use clap::Parser;
use console::Term;

mod argparse;
mod creator;

pub const CHARACTER: u8 = b'0';

fn main() {
    let args = argparse::Args::parse();

    if !args.yes {
        let term = Term::stdout();
        term.write_str(
            format!(
                "The bomb's extracted size will be approximately {} large. Continue? (Y/n) ",
                creator::format_bytes(
                    args.bytes
                        .saturating_mul(args.files.saturating_pow(args.layers as u32)),
                ),
            )
            .as_str(),
        )
        .unwrap();
        let answer = loop {
            match term.read_char().unwrap() {
                'y' | 'Y' => break true,
                'n' | 'N' => break false,
                _ => {}
            }
        };
        term.write_line(if answer { "y" } else { "n" }).unwrap();

        if !answer {
            return;
        }
    }

    creator::write(&args.path, args.bytes, args.layers, args.files)
        .map_err(|err| println!("{:?}", err))
        .ok();

    println!(
        "Done! The file is located at {}.zip",
        args.path.to_string_lossy()
    );
}
