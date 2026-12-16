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

    #[divan::bench(name = "0a_base (z3)")]
    fn base(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part2::run(filename, &content));
    }

    #[divan::bench(name = "0b_base_no_parsing")]
    fn base_no_parsing(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let (_, input) = read_input_u8!(None).unwrap();
                parse::parse(None, &input).unwrap()
            })
            .bench_values(|lines| part2::process(lines));
    }

    #[divan::bench(name = "1_good_lp")]
    fn good_lp(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part2_goodlp::run(filename, &content));
    }

    #[divan::bench(name = "2_gaussian")]
    fn gaussian(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part2_gaussian::run(filename, &content));
    }

    #[divan::bench(name = "3_gaussian_map")]
    fn gaussian_map(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| read_input_u8!(None).unwrap())
            .bench_values(|(filename, content)| part2_gaussian_map::run(filename, &content));
    }
}
