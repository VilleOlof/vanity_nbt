use criterion::{Criterion, Throughput, black_box, criterion_group, criterion_main};

const SNBT: &'static str = r#"{key: "a longer stringwith some stuff inside", 'longs':[L; 481l, 18L], enabled: true, disabled: 0b, num: 1, num_2: 8414, float: 481.f, ti: .148d, nested: {"again": {and_again: []}}}"#;

fn vanity() {
    let n = vanity_nbt::snbt::from_snbt(SNBT).unwrap();
    black_box(n);
}

fn quartz() {
    let n = quartz_nbt::snbt::parse(SNBT).unwrap();
    black_box(n);
}

fn valence() {
    let n = valence_nbt::snbt::from_snbt_str(SNBT).unwrap();
    black_box(n);
}

// fn fast() {
//     let n: fastnbt::Value = fastsnbt::from_str(SNBT).unwrap();
//     black_box(n);
// }

fn parse(c: &mut Criterion) {
    let mut g = c.benchmark_group("parse");
    g.throughput(Throughput::Bytes(SNBT.len() as u64));

    g.bench_function("vanity", |b| b.iter(|| vanity()));
    g.bench_function("quartz", |b| b.iter(|| quartz()));
    g.bench_function("valence", |b| b.iter(|| valence()));
    // g.bench_function("fast", |b| b.iter(|| fast()));

    g.finish();
}

pub fn criterion_benchmark(c: &mut Criterion) {
    // just to validate that they dont panic
    vanity();
    quartz();
    valence();
    // i WOULD include fastsnbt here if it even could parse basic ass snbt compounds
    // fast();

    // this test is also just unfair in its nature due to the other crates missing major features
    // added in newer versions in snbt, such as different typed lists, operations, signedness chars and more
    parse(c);
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
