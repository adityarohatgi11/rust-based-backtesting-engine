//! Performance benchmarks using Criterion

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use chrono::Utc;

// Note: Run with: cargo bench

// =============================================================================
// Order Matching Benchmarks
// =============================================================================

fn create_test_order(side: &str, price: Decimal, quantity: Decimal) -> TestOrder {
    TestOrder {
        side: side.to_string(),
        price,
        quantity,
    }
}

struct TestOrder {
    side: String,
    price: Decimal,
    quantity: Decimal,
}

fn bench_order_matching(c: &mut Criterion) {
    let mut group = c.benchmark_group("order_matching");

    // Benchmark: single order addition
    group.bench_function("add_order", |b| {
        b.iter(|| {
            let order = create_test_order("buy", dec!(150.00), dec!(100));
            black_box(order)
        })
    });

    // Benchmark: spread calculation
    group.bench_function("spread_calculation", |b| {
        let bid = dec!(149.95);
        let ask = dec!(150.05);
        b.iter(|| {
            black_box(ask - bid)
        })
    });

    // Benchmark: price comparison
    group.bench_function("price_comparison", |b| {
        let prices: Vec<Decimal> = (0..1000)
            .map(|i| Decimal::from(100 + i))
            .collect();
        b.iter(|| {
            black_box(prices.iter().max())
        })
    });

    group.finish();
}

// =============================================================================
// Decimal Arithmetic Benchmarks
// =============================================================================

fn bench_decimal_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("decimal_operations");

    let price = dec!(150.25);
    let quantity = dec!(100);

    group.bench_function("multiplication", |b| {
        b.iter(|| black_box(price * quantity))
    });

    group.bench_function("division", |b| {
        b.iter(|| black_box(price / quantity))
    });

    group.bench_function("addition_chain", |b| {
        b.iter(|| {
            let mut sum = dec!(0);
            for i in 0..100 {
                sum += Decimal::from(i);
            }
            black_box(sum)
        })
    });

    group.finish();
}

// =============================================================================
// String Processing Benchmarks
// =============================================================================

fn bench_string_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("string_processing");

    group.bench_function("symbol_uppercase", |b| {
        let symbol = "aapl";
        b.iter(|| black_box(symbol.to_uppercase()))
    });

    group.bench_function("json_parsing", |b| {
        let json_str = r#"{"symbol":"AAPL","price":150.25,"quantity":100}"#;
        b.iter(|| {
            black_box(serde_json::from_str::<serde_json::Value>(json_str).unwrap())
        })
    });

    group.bench_function("json_serialization", |b| {
        let data = serde_json::json!({
            "symbol": "AAPL",
            "price": 150.25,
            "quantity": 100
        });
        b.iter(|| black_box(serde_json::to_string(&data).unwrap()))
    });

    group.finish();
}

// =============================================================================
// Timestamp Benchmarks
// =============================================================================

fn bench_timestamp_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("timestamp");

    group.bench_function("now", |b| {
        b.iter(|| black_box(Utc::now()))
    });

    group.bench_function("format_rfc3339", |b| {
        let now = Utc::now();
        b.iter(|| black_box(now.to_rfc3339()))
    });

    group.finish();
}

// =============================================================================
// Collection Benchmarks
// =============================================================================

fn bench_collections(c: &mut Criterion) {
    let mut group = c.benchmark_group("collections");

    // BTreeMap (used for order book)
    group.bench_function("btreemap_insert_1000", |b| {
        b.iter(|| {
            let mut map = std::collections::BTreeMap::new();
            for i in 0..1000 {
                map.insert(i, i * 2);
            }
            black_box(map)
        })
    });

    // HashMap lookup
    group.bench_function("hashmap_lookup", |b| {
        let mut map = std::collections::HashMap::new();
        for i in 0..10000 {
            map.insert(format!("key_{}", i), i);
        }
        b.iter(|| black_box(map.get("key_5000")))
    });

    // Vec sort
    group.bench_function("vec_sort_1000", |b| {
        let data: Vec<i32> = (0..1000).rev().collect();
        b.iter(|| {
            let mut v = data.clone();
            v.sort();
            black_box(v)
        })
    });

    group.finish();
}

// =============================================================================
// Scaling Benchmarks
// =============================================================================

fn bench_scaling(c: &mut Criterion) {
    let mut group = c.benchmark_group("scaling");

    for size in [100, 1000, 10000].iter() {
        group.bench_with_input(BenchmarkId::new("order_processing", size), size, |b, &size| {
            let orders: Vec<_> = (0..size)
                .map(|i| create_test_order(
                    if i % 2 == 0 { "buy" } else { "sell" },
                    dec!(150.00) + Decimal::from(i % 100),
                    dec!(100),
                ))
                .collect();
            b.iter(|| {
                for order in &orders {
                    black_box(&order.price);
                }
            })
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_order_matching,
    bench_decimal_operations,
    bench_string_processing,
    bench_timestamp_operations,
    bench_collections,
    bench_scaling,
);

criterion_main!(benches);
