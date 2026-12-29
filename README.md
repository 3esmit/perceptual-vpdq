# vpdq

Version 0.1.0

Video PDQ in Rust with per-second image hashes for locating matching video segments.

| API | Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | --- | ---: | ---: | ---: | ---: |
| `hash` | pdqhash 0.2.9 | **77.05%** | 3.59×–7.92× | 4/4 | 4/4 |
| `hash_threat_exchange` | ThreatExchange | **64.18%** | 1.65×–4.04× | 4/4 | 4/4 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-vpdq.git --branch main vpdq
```

```rust
use vpdq::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = vpdq::hash(&[image, image], &[]).unwrap();
```

Pass 1 to 16,384 frames in display order at one frame per second. Use packed row-major RGB8 with each side between 1 and 512 pixels. Pass `&[]` for `thumbnails`.

Each entry in `Vec<(String, Vec<String>)>` pairs the original zero-based second as a decimal string with eight 256-bit hexadecimal PDQ hashes. Compare orientations by Hamming distance and group matching frames by time offset.

Frames with quality below 50 leave gaps in the timestamps. If every frame falls below the cutoff, the result is empty. The source matcher accepts up to 31 differing bits per frame.

Use `hash` for eight pdqhash 0.2.9 orientations per second. Use `hash_threat_exchange` for C++ VpdqHasher, which returns `Vec<(String, String)>` with only the original orientation. The C++ profile requires both sides to be at least 5 pixels. It computes luminance in single precision and skips the smoothing passes for 64×64 frames. Both functions preserve the original timestamps and use the same quality threshold.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. pdqhash 0.2.9

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | **87.38% less** | 7.92× | 437.113 | 3,462.828 |
| 7×512×512 noise | **73.43% less** | 3.76× | 25,133.796 | 94,599.783 |
| 10×180×120 pattern | **80.67% less** | 5.17× | 2,590.594 | 13,401.002 |
| 13×317×187 mixed | **72.12% less** | 3.59× | 9,901.476 | 35,511.13 |

### `hash_threat_exchange` vs. ThreatExchange

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | **75.27% less** | 4.04× | 157.814 | 638.094 |
| 7×512×512 noise | **65.87% less** | 2.93× | 30,635.809 | 89,754.52 |
| 10×180×120 pattern | **62.49% less** | 2.67× | 2,139.749 | 5,704.738 |
| 13×317×187 mixed | **39.51% less** | 1.65× | 11,403.234 | 18,849.984 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 5×64×64 gaps | 2166.9 | 4578.0 | 2287.7 |
| 7×512×512 noise | 113,411 | 123,565 | 39.79 |
| 10×180×120 pattern | 5500.9 | 15,714 | 386.0 |
| 13×317×187 mixed | 19,840 | 56,654 | 101.0 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 1091.2 | 3512.3 | 2.14 | 20.45 | 1.37 | 7.14 |
| 7×512×512 noise | 40,905 | 98,335 | 9.34 | 31.70 | 6.75 | 17.18 |
| 10×180×120 pattern | 3083.4 | 13,605 | 2.99 | 21.29 | 2.22 | 8.32 |
| 13×317×187 mixed | 11,041 | 38,371 | 4.79 | 24.00 | 3.76 | 11.71 |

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
| 5×64×64 gaps | 467.2 | 134.0 | 1091.2 | 0 | 100.00% | 114 | 0 | 0 |
| 7×512×512 noise | 40,981 | 208.9 | 33,861 | 7043.7 | 99.99% | 7 | 23520 | 1 |
| 10×180×120 pattern | 2438.4 | 238.5 | 3083.4 | 0 | 100.01% | 19 | 0 | 0 |
| 13×317×187 mixed | 16,200 | 222.7 | 7689.6 | 3351.7 | 99.69% | 7 | 7669 | 2 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 1.86 | 2.14 | 1.34 | 132 | 0 |
| 7×512×512 noise | 7.12 | 7.52 | 6.73 | 132 | 0 |
| 10×180×120 pattern | 2.49 | 2.99 | 2.20 | 132 | 0 |
| 13×317×187 mixed | 4.07 | 4.54 | 3.74 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 7×512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 10×180×120 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 13×317×187 mixed | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>hash_threat_exchange — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 5×64×64 gaps | 646.7 | 874.3 | 6336.6 |
| 7×512×512 noise | 71,541 | 167,174 | 32.64 |
| 10×180×120 pattern | 3416.1 | 9878.1 | 467.3 |
| 13×317×187 mixed | 34,491 | 29,708 | 87.69 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 217.5 | 653.7 | 2.02 | 1.91 | 1.25 | 7.14 |
| 7×512×512 noise | 26,585 | 101,191 | 9.10 | 9.02 | 6.55 | 17.16 |
| 10×180×120 pattern | 2441.3 | 6143.2 | 2.81 | 2.59 | 2.04 | 8.32 |
| 13×317×187 mixed | 13,467 | 20,462 | 4.54 | 4.35 | 3.51 | 11.62 |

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
| 5×64×64 gaps | 381.6 | 371.3 | 217.5 | 0 | 100.01% | 316 | 0 | 0 |
| 7×512×512 noise | 28,456 | 171.4 | 21,399 | 5185.9 | 99.58% | 7 | 23569 | 33 |
| 10×180×120 pattern | 9753.3 | 288.8 | 2441.3 | 0 | 100.01% | 23 | 0 | 0 |
| 13×317×187 mixed | 28,123 | 193.3 | 12,893 | 573.7 | 100.00% | 7 | 7644 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 5×64×64 gaps | 1.87 | 2.02 | 1.23 | 132 | 0 |
| 7×512×512 noise | 7.12 | 7.32 | 6.53 | 132 | 0 |
| 10×180×120 pattern | 2.43 | 2.81 | 2.02 | 132 | 0 |
| 13×317×187 mixed | 4.07 | 4.29 | 3.49 | 132 | 0 |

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

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Rust timings use the shared libraries from release/0.1. The reference measurements come from a separate run on the same inputs. CPU load can differ between runs.

Sizes list frame count, width and height. Both APIs receive decoded RGB frames. Each profile is checked against its own luminance and orientation rules.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

The default path derives all eight orientations from one DCT by transposing coefficients and changing signs. The ThreatExchange path checks quality before the DCT and computes only the original orientation. The default path rounds luminance to single precision after summing the RGB contributions, while ThreatExchange uses single precision throughout. On the 13-frame mixed clip at 317×187, both profiles keep the same nine seconds. Their original orientations differ by 17, 114 and 36 bits at seconds 3, 6 and 7. Two differences exceed the 31-bit matching threshold. Use the same profile for indexing and lookup.

### Lossless index storage

An index can store each 64-digit hexadecimal value as 32 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Preserve the sequence order and all associated metadata.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- [ThreatExchange reference source](https://github.com/facebook/ThreatExchange/tree/6f969578753cb3b772f2cf0005584d7c90beac16)

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-vpdq/blob/main/LICENSE).
