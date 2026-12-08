use common::read_input_u8;
use day08::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

mod part1_bench {
    use super::*;

    #[divan::bench(name = "0_generate_string")]
    fn generate_string(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part1::run(filename, &content));
    }

    #[divan::bench(name = "1_algorithmic")]
    fn algorithmic(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part1_algo::run(filename, &content));
    }
}

mod part2_bench {
    use super::*;

    #[divan::bench(name = "0_algorithmic")]
    fn algorithmic(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part2::run(filename, &content));
    }
}
