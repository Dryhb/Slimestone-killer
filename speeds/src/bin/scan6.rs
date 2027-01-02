//! `scan6 MOVES SEGMENTS SAMPLES SECONDS`: like `scan`, but only rings whose time shares no divisor with MOVES, and sampled when there are many.
//! With SAMPLES 0 all words, else laps that are alike but for a few delays.
use speeds::ring;
use std::sync::atomic::{AtomicUsize, Ordering};

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn main() {
    let a: Vec<usize> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (moves, n, samples, seconds) = (a[0], a[1], a[2], a[3] as u64);
    let len = n * moves;
    let mut seed = 11u64;
    let mut words = std::collections::BTreeSet::new();
    for k in 0..if samples == 0 { 3usize.pow(len as u32) } else { samples } {
        let word: Vec<i32> = if samples == 0 {
            (0..len).map(|i| [3, 4, 6][k / 3usize.pow(i as u32) % 3]).collect()
        } else {
            let lap: Vec<i32> = (0..n).map(|_| [3, 3, 4, 6][ring::random(&mut seed) % 4]).collect();
            let mut w = lap.repeat(moves);
            for _ in 0..1 + ring::random(&mut seed) % moves {
                let i = ring::random(&mut seed) % len;
                w[i] = [3, 4, 6][ring::random(&mut seed) % 3];
            }
            w
        };
        if gcd(word.iter().sum::<i32>() as usize, moves) == 1 {
            words.insert((0..len).map(|r| [&word[r..], &word[..r]].concat()).min().unwrap());
        }
    }
    let words: Vec<_> = words.into_iter().collect();
    let (next, found, done) = (AtomicUsize::new(0), std::sync::Mutex::new(vec![]), AtomicUsize::new(0));
    let began = std::time::Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                // Spread over the sorted list, so that a run that is cut short still saw all kinds.
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= words.len() || began.elapsed().as_secs() >= seconds {
                        break;
                    }
                    let word = &words[(i as u64 * 1_000_003 % words.len() as u64) as usize];
                    if ring::plan(word, moves).is_some() {
                        found.lock().unwrap().push(word.clone());
                    }
                    done.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    let mut found = found.into_inner().unwrap();
    found.sort_by_key(|w| (w.iter().sum::<i32>(), w.clone()));
    println!("moves {moves}, {n} segments: {} accepted of {} tried ({} words)", found.len(), done.into_inner(), words.len());
    for w in found.iter().take(30) {
        println!("  T={} {}", w.iter().sum::<i32>(), w.iter().map(i32::to_string).collect::<String>());
    }
}
