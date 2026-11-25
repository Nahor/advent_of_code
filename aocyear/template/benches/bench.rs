use std::hint::black_box;

use common::read_input_u8;
use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use template::*;

criterion_main!(benches);
criterion_group!(benches, part1, part2);

fn part1(c: &mut Criterion) {
    let mut group = c.benchmark_group("template/part1");
    group.bench_with_input(
        BenchmarkId::new("0_base", ""),
        &read_input_u8!(None).unwrap(),
        |bencher, (filename, content)| {
            bencher.iter(|| part1::run(filename.clone(), black_box(&content)).unwrap())
        },
    );
    group.finish();
}

fn part2(c: &mut Criterion) {
    let mut group = c.benchmark_group("template/part2");
    group.bench_with_input(
        BenchmarkId::new("0_base", ""),
        &read_input_u8!(None).unwrap(),
        |bencher, (filename, content)| {
            bencher.iter(|| part2::run(filename.clone(), black_box(&content)).unwrap())
        },
    );
    group.finish();
}
