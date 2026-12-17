// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! One channel into three ways, the third way 1.5 ms late. Run: `cargo run --example use_it`.
use serde_json::json;
use wbs_crossover::M418;

fn main() {
    let mut xov = M418::new();
    xov.set(json!({"ways": 3, "f1": 250.0, "f2": 2500.0, "d3": 1.5}).as_object().unwrap()).unwrap();
    let input = vec![0.1f32; 480];
    let mut ways = Vec::new(); // ways[way][channel][frame]
    xov.split(48000, &[&input], &mut ways);
    assert_eq!((ways.len(), ways[0].len(), ways[0][0].len()), (3, 1, 480));
    assert_eq!(xov.samples(2), 72);
}
