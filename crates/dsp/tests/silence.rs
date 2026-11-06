use pwe_core::{AudioBuffer, AudioFormat, ParamSet};

use pwe_dsp::EFFECTS;

const RATE: u32 = 48_000;

#[test]
fn every_effect_maps_silence_to_silence() {
    let mut offenders = Vec::new();
    for descriptor in EFFECTS {
        let params = ParamSet::new((descriptor.specs)());
        let mut effect = (descriptor.build)(params);
        effect.prepare(AudioFormat::new(RATE, 2));
        let mut peak = 0.0_f32;
        for _ in 0..8 {
            let mut buffer = AudioBuffer::new(2, 512);
            buffer
                .configure(2, 512)
                .expect("the buffer should configure");
            effect.process(&mut buffer);
            peak = peak.max(buffer.peak());
        }
        if peak > 1e-6 {
            offenders.push(format!("{}: {peak:e}", descriptor.id));
        }
    }
    assert!(
        offenders.is_empty(),
        "these effects emit energy from silence: {}",
        offenders.join(", ")
    );
}
