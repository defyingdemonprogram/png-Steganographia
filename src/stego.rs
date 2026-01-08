use std::error::Error;

pub fn hide_message(input_path: &str, output_path: &str, msg: &[u8]) -> Result<(), Box<dyn Error>> {
    let mut img = image::open(input_path)?.to_rgba8();

    let (width, height) = img.dimensions();

    // We need 4 bytes for length + msg.len() bytes → total bits: (4 + msg.len()) * 8
    let total_bytes = 4 + msg.len();
    let needed_bits = total_bytes * 8;
    let available_bits = (width * height * 3) as usize; // 3 channels: RGB

    if needed_bits > available_bits {
        return Err(format!(
            "Message too large: need {} bits, but image only has {} bits ({}x{})",
            needed_bits, available_bits, width, height
        )
        .into());
    }

    // Prepare data: [length (4 bytes, big-endian)] + message
    let mut data = Vec::with_capacity(total_bytes);
    data.extend_from_slice(&(msg.len() as u32).to_be_bytes());
    data.extend_from_slice(msg);

    let mut bit_index = 0;

    for (_, _, pixel) in img.enumerate_pixels_mut() {
        for c in 0..3 { // R, G, B only
            if bit_index >= needed_bits {
                img.save(output_path)?;
                return Ok(());
            }

            let byte = data[bit_index / 8];
            let bit = (byte >> (7 - (bit_index % 8))) & 1;

            pixel[c] = (pixel[c] & 0xFE) | bit;
            bit_index += 1;
        }
    }

    // If we get here, image was large enough
    img.save(output_path)?;
    Ok(())
}

// Extract N bytes from PNG LSB
pub fn extract_message(input_path: &str, expected_bytes: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let img = image::open(input_path)?.to_rgba8();
    let (width, height) = img.dimensions();
    let available_bits = width as usize * height as usize * 3;
    
    // We need expected_bytes * 8 bits to extract the message
    let needed_bits = expected_bytes * 8;

    if needed_bits > available_bits {
        return Err(format!(
            "Image too small to contain {} bytes: need {} bits, but image only has {} bits ({}x{})",
            expected_bytes, needed_bits, available_bits, width, height
        )
        .into());
    }

    // Extract the message bits directly (skip the 32-bit length prefix)
    let mut all_bits = Vec::with_capacity(needed_bits);
    let mut bit_count = 0;
    
    // Skip the first 32 bits (length prefix) and extract the message
    'outer: for (_, _, pixel) in img.enumerate_pixels() {
        for c in 0..3 {
            if bit_count < 32 {
                // Skip the length prefix bits
                bit_count += 1;
                continue;
            }
            
            if all_bits.len() >= needed_bits {
                break 'outer;
            }
            
            all_bits.push(pixel[c] & 1);
        }
    }

    // Convert bits to bytes
    let mut msg = Vec::with_capacity(expected_bytes);
    for chunk in all_bits.chunks(8) {
        let mut byte = 0u8;
        for (i, &bit) in chunk.iter().enumerate() {
            byte |= bit << (7 - i);
        }
        msg.push(byte);
    }
    
    Ok(msg)
}
