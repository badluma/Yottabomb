# Yottabomb 

A fully customizable zip bomb creator written in Rust that can fill any hard drive up easily. 

> This program is intended for educational purposes only. Use it responsibly and at your own risk. No maintainer is responsible for any damage caused by the use of this program. 

## Features

- Full customizability for layers, files per layer and payload file size
- Estimated final extracted size preview before creation
- Progress bar for creation and cloning of files and layers
- Automatically skip prompts with the `--yes` flag for CI/CD pipelines or agents

## Install

You can install this program using the `cargo` package manager, which ships with Rust.
If you don't have Rust installed yet, you can install it [here](https://rustup.rs/).

```bash
cargo install yottabomb
```

You can also clone the entire repository and build it from source using this command on Unix systems.

```bash
git clone https://github.com/badluma/yottabomb.git
cd yottabomb
cargo build --release
```

Alternatively, you can download a prebuilt binary for your platform from the [releases page](https://github.com/badluma/yottabomb/releases/latest).

## Usage

The program comes with 7 total arguments and options:

- `<PATH>`: The path where the zip bomb will be created. This is a required argument.

- `-l/--layers <LAYERS>`: The number of layers in the zip bomb. Default is 7.
- `-f/--files <FILES>`: The number of files per layer. Default is 100.
- `-b/--bytes <BYTES>`: The size of the payload file in bytes. Default is 100000.
- `-y/--yes`: Automatically answer yes to all prompts.

- `-h/--help`: Show all options and arguments.
- `-V/--version`: Show the currently installed version of the program.

An example for creating a file which has an uncompressed size of 1 Billion Gigabytes:

```bash
yottabomb -l 7 -f 10 -b 10000000 ./bomb
```

> Note that you have to extract the bomb recursively to get the full size.
