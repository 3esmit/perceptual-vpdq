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

Use `hash` for eight pdqhash 0.2.9 orientations per second. Use `hash_threat_exchange` for C++ VpdqHasher at 6f96957, which returns `Vec<(String, String)>` with only the original orientation. The C++ profile requires both sides to be at least 5 pixels. It computes luminance in single precision and skips the smoothing passes for 64×64 frames. Both functions preserve the original timestamps and use the same quality threshold.

## Implementation notes

The default path derives all eight orientations from one DCT by transposing coefficients and changing signs. The ThreatExchange path checks quality before the DCT and computes only the original orientation. The default path rounds luminance to single precision after summing the RGB contributions, while ThreatExchange uses single precision throughout. On the mixed 317×187 clip, both profiles retained the same nine seconds, but their original orientations differed by 17, 114 and 36 bits at seconds 3, 6 and 7 respectively.

### Lossless index storage

An index can store each 64-digit hexadecimal value as 32 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Preserve the sequence order and all associated metadata. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 8 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Sizes list frame count, width and height. Both APIs receive decoded RGB frames. Each profile is checked against its own luminance and orientation rules.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and pdqhash 0.2.9

All 4 outputs matched. Rust had a lower median in 4 of 4 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 366.8 | 362.9 | 514.7 | 3462.8 | 4578.0 | 9.543× | 2755.7 |
| 7×512×512 noise | 19,910 | 28,615 | 71,739 | 94,600 | 123,565 | 3.306× | 34.95 |
| 10×180×120 pattern | 2095.2 | 2626.8 | 5941.5 | 13,401 | 15,714 | 5.102× | 380.7 |
| 13×317×187 mixed | 8167.6 | 11,194 | 31,100 | 35,511 | 56,654 | 3.172× | 89.34 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 460.6 | 3512.3 | 2.23 | 20.45 | 1.52 | 7.20 |
| 7×512×512 noise | 45,403 | 98,335 | 9.40 | 31.70 | 6.79 | 17.23 |
| 10×180×120 pattern | 2417.9 | 13,605 | 2.93 | 21.29 | 2.21 | 8.38 |
| 13×317×187 mixed | 11,544 | 38,371 | 4.66 | 24.00 | 3.72 | 11.77 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 61,440 | 35,331 | 35,331 | 105 / 80 | 170,116 | 3,012 |
| 7×512×512 noise | 5,505,024 | 2,103,814 | 2,103,814 | 148 / 113 | 14,701,511 | 5,319 |
| 10×180×120 pattern | 648,000 | 180,633 | 180,633 | 211 / 162 | 1,745,578 | 7,818 |
| 13×317×187 mixed | 2,311,881 | 482,613 | 482,613 | 270 / 210 | 6,194,757 | 7,113 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 484.6 | 161.5 | 460.6 | 0 | 99.99% | 137 | 0 | 1 |
| 7×512×512 noise | 27,308 | 183.5 | 37,514 | 7889.9 | 100.00% | 7 | 23520 | 0 |
| 10×180×120 pattern | 4276.7 | 235.3 | 2417.9 | 0 | 100.01% | 19 | 0 | 0 |
| 13×317×187 mixed | 13,067 | 197.0 | 10,907 | 636.9 | 100.00% | 7 | 7661 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 1.98 | 2.23 | 1.46 | 132 | 0 |
| 7×512×512 noise | 7.23 | 7.52 | 6.74 | 132 | 0 |
| 10×180×120 pattern | 2.55 | 2.93 | 2.16 | 132 | 0 |
| 13×317×187 mixed | 4.13 | 4.44 | 3.66 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 7×512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 10×180×120 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 13×317×187 mixed | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

### `hash_threat_exchange` and ThreatExchange 6f969578

All 4 outputs matched. Rust had a lower median in 4 of 4 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 238.2 | 158.4 | 2744.5 | 638.1 | 874.3 | 4.028× | 6311.9 |
| 7×512×512 noise | 18,847 | 26,393 | 59,904 | 89,755 | 167,174 | 3.401× | 37.89 |
| 10×180×120 pattern | 1858.3 | 2388.6 | 5235.7 | 5704.7 | 9878.1 | 2.388× | 418.7 |
| 13×317×187 mixed | 7207.7 | 15,685 | 29,607 | 18,850 | 29,708 | 1.202× | 63.76 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 410.5 | 653.7 | 2.02 | 1.91 | 1.31 | 7.20 |
| 7×512×512 noise | 22,864 | 101,191 | 9.20 | 9.02 | 6.62 | 17.22 |
| 10×180×120 pattern | 2902.2 | 6143.2 | 2.81 | 2.59 | 2.10 | 8.38 |
| 13×317×187 mixed | 9176.7 | 20,462 | 4.57 | 4.35 | 3.58 | 11.68 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 61,440 | 16,771 | 16,771 | 18 / 8 | 82,500 | 452 |
| 7×512×512 noise | 5,505,024 | 2,099,974 | 2,099,974 | 43 / 15 | 14,695,463 | 839 |
| 10×180×120 pattern | 648,000 | 174,873 | 174,873 | 61 / 22 | 1,736,938 | 1,418 |
| 13×317×187 mixed | 2,311,881 | 476,853 | 476,853 | 67 / 20 | 6,183,141 | 1,353 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 629.3 | 369.8 | 410.5 | 0 | 99.99% | 315 | 0 | 1 |
| 7×512×512 noise | 22,464 | 198.9 | 18,992 | 3871.4 | 99.99% | 7 | 23569 | 1 |
| 10×180×120 pattern | 2757.4 | 258.7 | 2898.3 | 3.80 | 100.01% | 20 | 0 | 0 |
| 13×317×187 mixed | 17,448 | 140.6 | 9176.7 | 0 | 100.00% | 7 | 7644 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 1.86 | 2.02 | 1.25 | 132 | 0 |
| 7×512×512 noise | 7.12 | 7.32 | 6.55 | 132 | 0 |
| 10×180×120 pattern | 2.48 | 2.81 | 2.04 | 132 | 0 |
| 13×317×187 mixed | 4.00 | 4.28 | 3.51 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 7×512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 10×180×120 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 13×317×187 mixed | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Other implementations in the earlier benchmark</summary>

The following timings come from the previous comparison on its standard input. They are kept separate because the measurement sessions and some output formats differ.

| Earlier input | Implementation | Median µs | p95 µs | Output or scope |
| --- | --- | ---: | ---: | ---: |
| 10×180×120 | pdqhash 0.1.1 Rust (original orientation) | 3667.5 | 4215.2 | original orientation only |
| 10×180×120 | pdqhash 0.2.11 | 6114.6 | 16,894 | no difference recorded |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/facebook/ThreatExchange/tree/6f969578753cb3b772f2cf0005584d7c90beac16>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-vpdq/blob/00a8d7d1252bdd40ffce6b9180d42acbcd726ab0/LICENSE).
