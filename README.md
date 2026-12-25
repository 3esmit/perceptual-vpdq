# perceptual-vpdq

Video PDQ in Rust with per-second image hashes for locating matching video segments.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-vpdq.git perceptual-vpdq
```

```rust
use perceptual_vpdq::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_vpdq::hash(&[image, image], &[]).unwrap();
```

Pass 1 to 16,384 frames in display order at one frame per second. Use packed row-major RGB8 with each side between 1 and 512 pixels. Pass `&[]` for `thumbnails`.

Each entry in `Vec<(String, Vec<String>)>` pairs the original zero-based second as a decimal string with eight 256-bit hexadecimal PDQ hashes. Compare orientations by Hamming distance and group matching frames by time offset.

Frames with quality below 50 leave gaps in the timestamps. If every frame falls below the cutoff, the result is empty. The source matcher accepts up to 31 differing bits per frame.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/facebook/ThreatExchange/tree/6f969578753cb3b772f2cf0005584d7c90beac16>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
