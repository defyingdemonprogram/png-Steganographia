## PNG (Portable Network Graphics)

`PNG` is a **lossless image format**, making it suitable for techniques like **steganography**, where data can be hidden without degrading image quality.

This project demonstrates hiding a secret message inside a PNG image.

## Usage

Build and run the project using Cargo:

```bash
cargo run
```

Hide a secret message inside a PNG file:

```bash
./target/debug/png hide input.png output.png "Hi this is the secret message"
```

### Command format

```bash
png hide <input.png> <output.png> "<secret message>"
```

* `input.png` — original PNG image
* `output.png` — PNG image with embedded message
* `secret message` — text to hide in the image

## References

* [Steganography – Wikipedia](https://en.wikipedia.org/wiki/Steganography)
