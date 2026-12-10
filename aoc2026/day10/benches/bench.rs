use common::read_input_u8;
use day10::*;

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

    #[divan::bench(name = "0b_base_no_parsing")]
    fn base_no_parsing(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let (_, input) = read_input_u8!(None).unwrap();
                parse::parse(None, &input).unwrap()
            })
            .bench_values(|lines| part1::process(lines));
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

    #[divan::bench(name = "0b_base_no_parsing")]
    fn base_no_parsing(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let (_, input) = read_input_u8!(None).unwrap();
                parse::parse(None, &input).unwrap()
            })
            .bench_values(|lines| part2::process(lines));
    }

    #[divan::bench(name = "1_dijkstra")]
    fn dijkstra(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let (_, input) = read_input_u8!(None).unwrap();
                parse::parse(None, &input).unwrap()
            })
            .bench_values(|lines| part2_dijkstra::process(lines));
    }

    #[divan::bench(name = "2_astar")]
    fn astar(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| {
                let (_, input) = read_input_u8!(None).unwrap();
                parse::parse(None, &input).unwrap()
            })
            .bench_values(|lines| part2_astar::process(lines));
    }
}
