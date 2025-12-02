use criterion::{criterion_group, criterion_main, Criterion};
use onebrc_rust::onebrc;

fn bench_onebrc(c: &mut Criterion) {
    c.bench_function("onebrc", |b| {
        b.iter(|| onebrc());
    });
}

criterion_group!(benches, bench_onebrc);
criterion_main!(benches);
