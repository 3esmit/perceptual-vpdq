//! Video PDQ fingerprints for RGB frames sampled once per second.
use crate::Rgb;
use perceptual_pdq as pdq;

pub fn hash(frames: &[Rgb<'_>]) -> Result<Vec<(String, Vec<String>)>, &'static str> {
    // Frame offsets used for matching must include low-quality seconds.
    let mut result = Vec::new();
    for (second, image) in frames.iter().enumerate() {
        let variants = pdq::hash(image)?;
        if !variants.is_empty() {
            result.push((second.to_string(), variants));
        }
    }
    Ok(result)
}

#[test]
fn keeps_original_seconds_and_repeated_frames_across_quality_gaps() {
    let pixels: Vec<u8> = (0..64 * 64 * 3).map(|i| (i * 37) as u8).collect();
    let pattern = Rgb {
        width: 64,
        height: 64,
        pixels: &pixels,
    };
    let blank = Rgb {
        pixels: &[0; 64 * 64 * 3],
        ..pattern
    };
    let variants = pdq::hash(&pattern).unwrap();
    assert_eq!(variants.len(), 8);
    assert_eq!(
        hash(&[pattern, blank, blank, pattern]).unwrap(),
        [
            ("0".to_owned(), variants.clone()),
            ("3".to_owned(), variants)
        ]
    );
    assert!(hash(&[blank]).unwrap().is_empty());
}
