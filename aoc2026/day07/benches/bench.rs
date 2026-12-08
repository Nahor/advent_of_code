use common::read_input_u8;
use day07::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

mod part1_bench {
    use super::*;

    #[divan::bench(name = "0a_base")]
    fn base(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part1::run(filename, &content));
    }
}

mod part2_bench {
    use super::*;

    #[divan::bench(name = "0a_base")]
    fn base(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part2::run(filename, &content));
    }
}
