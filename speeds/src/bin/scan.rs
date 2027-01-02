//! `scan [--moves B] [--most N] [--samples S]`: which rings the planner takes at all, without building any.
//! All words of delays for up to 3 segments, S random ones for more, only those whose sum has no divisor with B.
use speeds::ring;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str, or: usize| args.iter().position(|a| a == name).map(|i| args[i + 1].parse().unwrap()).unwrap_or(or);
    let (moves, most, samples) = (arg("--moves", 3), arg("--most", 5), arg("--samples", 20000));
    let mut seed = 7u64;
    for n in 2..=most {
        let len = n * moves;
        let all = 3usize.pow(len as u32);
        let mut words = std::collections::BTreeSet::new();
        for k in 0..if n <= 3 { all } else { samples } {
            let word: Vec<i32> = if n <= 3 {
                (0..len).map(|i| [3, 4, 6][k / 3usize.pow(i as u32) % 3]).collect()
            } else {
                // Mostly one delay, with a few others.
                let base = [3, 4, 6][ring::random(&mut seed) % 3];
                let mut w = vec![base; len];
                for _ in 0..1 + ring::random(&mut seed) % 4 {
                    let i = ring::random(&mut seed) % len;
                    w[i] = [3, 4, 6][ring::random(&mut seed) % 3];
                }
                w
            };
            if word.iter().sum::<i32>() % moves as i32 == 0 {
                continue;
            }
            // A turned ring is the same ring.
            words.insert((0..len).map(|r| [&word[r..], &word[..r]].concat()).min().unwrap());
        }
        let words: Vec<_> = words.into_iter().collect();
        let (next, found) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(vec![]));
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    while let Some(word) = words.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                        if ring::plan(word, moves).is_some() {
                            found.lock().unwrap().push(word.clone());
                        }
                    }
                });
            }
        });
        let mut found = found.into_inner().unwrap();
        found.sort_by_key(|w| (w.iter().sum::<i32>(), w.clone()));
        println!("moves {moves}, {n} segments: {} of {} words accepted", found.len(), words.len());
        for w in found.iter().take(25) {
            println!("  T={} {w:?}", w.iter().sum::<i32>());
        }
    }
}
