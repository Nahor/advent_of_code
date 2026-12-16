use common::read_input_u8;
use day02::*;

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
            .bench_values(|(filename, content)| part1::run(filename, &content).unwrap());
    }
}

mod part2_bench {
    use super::*;

    #[divan::bench(name = "0_base")]
    fn base(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part2::run(filename, &content).unwrap());
    }

    #[divan::bench(name = "1_processing")]
    fn processing(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let (_, input) = read_input_u8!(None).unwrap();
                parse::parse(None, &input).unwrap()
            })
            .bench_values(|waypoints| part2::process(&waypoints).unwrap());
    }
}
