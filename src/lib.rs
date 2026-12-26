#![doc = include_str!("../README.md")]
//! Video PDQ fingerprints for decoded RGB frames.
#![forbid(unsafe_code)]

pub use perceptual_core::Rgb;

mod algorithm;
mod threat_exchange;

/// Hash one RGB8 frame per second, with each side between 1 and 512 pixels.
/// Each entry holds the original second as a string and the eight PDQ variants.
/// Low-quality frames leave gaps in the sequence. Pass an empty `thumbnails` slice.
///
/// Supply 1 to 16,384 frames. Invalid frame data or thumbnails return an error.
pub fn hash(
    frames: &[Rgb<'_>],
    thumbnails: &[u8],
) -> Result<Vec<(String, Vec<String>)>, &'static str> {
    validate(frames, thumbnails, 1)?;
    algorithm::hash(frames)
}

/// Return the single original orientation per retained second used by
/// ThreatExchange's C++ VpdqHasher. Both sides must be at least five
/// pixels. The other frame and thumbnail rules match [`hash`].
pub fn hash_threat_exchange(
    frames: &[Rgb<'_>],
    thumbnails: &[u8],
) -> Result<Vec<(String, String)>, &'static str> {
    validate(frames, thumbnails, 5)?;
    Ok(frames
        .iter()
        .enumerate()
        .filter_map(|(second, frame)| {
            threat_exchange::original(frame).map(|hash| (second.to_string(), hash))
        })
        .collect())
}

fn validate(frames: &[Rgb<'_>], thumbnails: &[u8], min_side: usize) -> Result<(), &'static str> {
    if frames.is_empty() {
        return Err("expected at least one video frame");
    }
    if frames.len() > 16384 {
        return Err("too many video frames");
    }
    if !thumbnails.is_empty() {
        return Err("invalid keyframe thumbnails");
    }
    for frame in frames {
        if !(min_side..=512).contains(&frame.width)
            || !(min_side..=512).contains(&frame.height)
            || frame.pixels.len() != frame.width * frame.height * 3
        {
            return Err("invalid video frame");
        }
    }
    Ok(())
}

#[test]
fn rejects_empty_and_malformed_frames() {
    assert_eq!(hash(&[], &[]), Err("expected at least one video frame"));
    let bad = Rgb {
        width: usize::MAX,
        height: 1,
        pixels: &[],
    };
    assert_eq!(hash(&[bad], &[]), Err("invalid video frame"));
}

#[test]
fn low_quality_frames_are_valid() {
    let frame = Rgb {
        width: 1,
        height: 1,
        pixels: &[0; 3],
    };
    assert!(hash(&[frame], &[]).unwrap().is_empty());
    assert_eq!(
        hash(&[frame], &[0; 1024]),
        Err("invalid keyframe thumbnails")
    );
}

#[test]
fn native_frames_avoid_filtering_at_64_and_keep_offsets() {
    let pixels: Vec<_> = (0..64 * 64)
        .flat_map(|i| {
            let x = i % 64;
            [(13 * x) as u8, (5 * x) as u8, 0]
        })
        .collect();
    let image = Rgb {
        width: 64,
        height: 64,
        pixels: &pixels,
    };

    let empty = Rgb {
        pixels: &[0; 64 * 64 * 3],
        ..image
    };
    let got = hash_threat_exchange(&[empty, image], &[]).unwrap();
    assert_eq!(
        got,
        [(
            "1".to_string(),
            "96b699186cb456f74c580f435b37f1905932b718931c1b3649cba74552da769b".to_string()
        )]
    );
    assert!(hash_threat_exchange(&[empty], &[1]).is_err());
    assert!(hash_threat_exchange(&[], &[]).is_err());
}

#[test]
fn native_frames_require_at_least_five_pixels_on_both_axes() {
    for (width, height) in [(1, 1), (4, 32), (32, 4), (5, 5)] {
        let frame = Rgb {
            width,
            height,
            pixels: &vec![0; 3 * width * height],
        };
        assert_eq!(
            hash_threat_exchange(&[frame], &[]).is_ok(),
            width.min(height) >= 5
        );
        assert!(hash(&[frame], &[]).unwrap().is_empty());
    }
}
