//! pluginval (strictness 5) drives every parameter with random automation and
//! fails the plugin if any output sample is NaN or infinite. This is that
//! drive, deterministically: all 250 parameters jump to random in-range
//! values every block (and, in the second test, slam between their extremes),
//! the transport plays, and every output the host can connect — the Mix and
//! all aux buses — must stay finite.

mod common;

use common::{PLAYING, activate, with_song};
use orb_plugin::core::{AUX_OUTPUTS, AuxOut};
use orb_plugin::instance::OrbParams;
use orb_plugin::params::{COUNT, SPECS};

/// A tiny deterministic PRNG (xorshift64*), so a failure reproduces exactly.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Plays `blocks` blocks of 512 frames at 44.1 kHz, `drive` rewriting the
/// parameter values before each block; panics on the first non-finite sample,
/// naming the output and the values in force.
fn drive(p: &OrbParams, blocks: usize, mut drive: impl FnMut(usize, &mut [i32; COUNT])) {
    let mut core = activate(p, 44_100);
    let mut values = p.values();
    let (mut l, mut r) = (vec![0f32; 512], vec![0f32; 512]);
    let mut buses = vec![vec![0f32; 512]; 2 * AUX_OUTPUTS];
    for block in 0..blocks {
        drive(block, &mut values);
        let mut it = buses.iter_mut();
        let mut aux: AuxOut = std::array::from_fn(|_| {
            let (bl, br) = (it.next().unwrap(), it.next().unwrap());
            Some([&mut bl[..], &mut br[..]])
        });
        core.process_aux(&mut l, &mut r, &mut aux, &values, &PLAYING, &[]);
        let check = |name: &str, buf: &[f32]| {
            for (i, &x) in buf.iter().enumerate() {
                assert!(
                    x.is_finite(),
                    "block {block} frame {i}: {name} is {x}, values {values:?}"
                );
            }
        };
        check("mix L", &l);
        check("mix R", &r);
        for (c, pair) in buses.chunks(2).enumerate() {
            check(&format!("aux {c} L"), &pair[0]);
            check(&format!("aux {c} R"), &pair[1]);
        }
    }
}

#[test]
fn random_automation_stays_finite() {
    for seed in [1u64, 0x338, 0xDEAD_BEEF] {
        let p = with_song("full_mix");
        let mut rng = Rng(seed);
        drive(&p, 400, |_, values| {
            for (i, v) in values.iter_mut().enumerate() {
                let s = &SPECS[i];
                *v = s.min as i32 + rng.below((s.max - s.min) as u64 + 1) as i32;
            }
        });
    }
}

#[test]
fn extreme_automation_stays_finite() {
    let p = with_song("full_mix");
    drive(&p, 400, |block, values| {
        for (i, v) in values.iter_mut().enumerate() {
            let s = &SPECS[i];
            // alternate all-min / all-max, offset per parameter so neighbours
            // are at opposite extremes half the time
            *v = if (block + i) % 2 == 0 {
                s.max as i32
            } else {
                s.min as i32
            };
        }
    });
}
