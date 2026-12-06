use common::read_input_u8;
use day05::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

mod part1_bench {
    use super::*;

    #[divan::bench(name = "0_base")]
    fn base(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part1::run(filename, &content));
    }

    #[divan::bench(name = "1_vecdeque")]
    fn vecdeque(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part1_vecdeque::run(filename, &content));
    }
}

mod part2_bench {
    use super::*;

    #[divan::bench(name = "0_base")]
    fn base(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part2::run(filename, &content));
    }

    #[divan::bench(name = "1_single_map")]
    fn single_map(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part2_single_map::run(filename, &content));
    }

    #[divan::bench(name = "2_vecdeque")]
    fn vecdeque(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part2_vecdeque::run(filename, &content));
    }
}
