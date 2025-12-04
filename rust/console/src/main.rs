fn main() {

    let encoded = base64_utils::to_base_64_int("Hello, world!");
    println!("Encoded: {}", encoded);

    match base64_utils::from_base_64_int(&encoded) {
        Ok(decoded) => println!("Decoded: {}", decoded),
        Err(e) => println!("Decoding failed: {}", e),
    }
    
}
