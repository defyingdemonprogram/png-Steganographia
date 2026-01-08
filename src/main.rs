mod stego;

use std::env;
use std::process;

fn print_usage(program: &str) {
    println!("PNG Steganography Tool");
    println!();
    println!("Usage:");
    println!("  {} hide <input.png> <output.png> <message>", program);
    println!("  {} extract <input.png> <expected_bytes>", program);
    println!("  {} (--help | -h)", program);
    println!();
    println!("Examples:");
    println!("  {} hide cover.png secret.png \"Hello, World!\"", program);
    println!("  {} extract secret.png 13", program);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let program = &args[0];

    if args.len() < 2 {
        print_usage(program);
        process::exit(1);
    }

    match args[1].as_str() {
        "hide" => {
            if args.len() != 5 {
                eprintln!("[-] Error: 'hide' requires exactly 3 arguments: <input> <output> <message>");
                print_usage(program);
                process::exit(1);
            }

            let input_path = &args[2];
            let output_path = &args[3];
            let message = &args[4];

            match stego::hide_message(input_path, output_path, message.as_bytes()) {
                Ok(()) => println!("[+] Message successfully hidden in '{}'", output_path),
                Err(e) => {
                    eprintln!("[-] Failed to hide message: {}", e);
                    process::exit(1);
                }
            }
        }

        "extract" => {
            if args.len() != 4 {
                eprintln!("[-] Error: 'extract' requires exactly 2 arguments: <input> <num_bytes>");
                print_usage(program);
                process::exit(1);
            }

            let input_path = &args[2];
            let num_bytes: usize = match args[3].parse() {
                Ok(0) => {
                    eprintln!("[-] Error: expected_bytes must be greater than 0");
                    process::exit(1);
                },
                Ok(n) => n,
                Err(_) => {
                    eprintln!("[-] Error: <expected_bytes> must be a valid positive integer");
                    process::exit(1);
                }
            };

            match stego::extract_message(input_path, num_bytes) {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes);
                    println!("[+] Extracted message ({} bytes):\n{}", bytes.len(), text);
                }
                Err(e) => {
                    eprintln!("[-] Failed to extract message: {}", e);
                    process::exit(1);
                }
            }
        }

        "--help" | "-h" => {
            print_usage(program);
        }

        _ => {
            eprintln!("[-] Unknown command: {}", args[1]);
            print_usage(program);
            process::exit(1);
        }
    }
}
