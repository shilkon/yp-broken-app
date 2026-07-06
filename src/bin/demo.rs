use broken_app::algo;

use rand::Rng;

fn main() {
    let fib = algo::fast_fib(40);
    println!("fib(40): {}", fib);

    let mut rng = rand::rng();
    let range_vec: Vec<u64> = std::iter::repeat_with(|| rng.random_range(0..10_000))
        .take(15_000)
        .collect();

    let uniq = algo::fast_dedup(&range_vec);
    println!("dedup size: {}", uniq.len());
}
