//! Fast convolution, compared with SciPy.

mod common;

use binaural_renderer::dsp::{BINS, BLOCK, Convolver, FftPair, filter_spectra, partitions_for};
use common::{assert_close, blocks, load_fixture};
use serde::Deserialize;

#[derive(Deserialize)]
struct Convolutions {
    input: Vec<f32>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    filter: Vec<f32>,
    output: Vec<f64>,
}

fn run(input: &[f32], filter: &[f32], partitions: usize) -> Vec<f32> {
    let mut fft = FftPair::new();
    let mut spectra = vec![Default::default(); partitions * BINS];
    filter_spectra(&mut fft, filter, &mut spectra);
    let mut convolver = Convolver::new(partitions);
    let mut result = Vec::new();
    for block in blocks(input) {
        let mut output = [0.0; BLOCK];
        convolver.push(&mut fft, block);
        convolver.apply(&mut fft, &spectra, &mut output);
        result.extend(output);
    }
    result
}

#[test]
fn matches_scipy_for_every_filter_length() {
    let fixture: Convolutions = load_fixture("convolution");
    assert_eq!(fixture.cases.len(), 7);
    for case in fixture.cases {
        let needed = partitions_for(case.filter.len());
        // Unused extra partitions must not change anything.
        for partitions in [needed, needed + 2] {
            let output = run(&fixture.input, &case.filter, partitions);
            assert_close(&output, &case.output, 2e-5);
        }
    }
}

#[test]
fn a_single_one_changes_nothing() {
    let input: Vec<f32> = (0..4 * BLOCK).map(|i| (i as f32 * 0.1).sin()).collect();
    let expected: Vec<f64> = input.iter().map(|v| f64::from(*v)).collect();
    assert_close(&run(&input, &[1.0], 1), &expected, 1e-6);
}

#[test]
fn partition_counts() {
    assert_eq!(partitions_for(0), 1);
    assert_eq!(partitions_for(BLOCK), 1);
    assert_eq!(partitions_for(BLOCK + 1), 2);
}
