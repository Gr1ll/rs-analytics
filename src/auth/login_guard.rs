use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use tokio::sync::Semaphore;

const MAX_ATTEMPTS: u32 = 10;
const WINDOW: Duration = Duration::from_secs(60);
const PRUNE_THRESHOLD: usize = 10_000;
const MAX_CONCURRENT_VERIFICATIONS: usize = 4;

pub struct LoginGuard {
    attempts: Mutex<Attempts>,
    pub verifications: Semaphore,
    pub dummy_hash: String,
    trust_proxy: bool,
}

struct Attempts {
    by_ip: HashMap<IpAddr, (Instant, u32)>,
    last_prune: Instant,
}

impl LoginGuard {
    pub fn new(dummy_hash: String, trust_proxy: bool) -> Self {
        Self {
            attempts: Mutex::new(Attempts {
                by_ip: HashMap::new(),
                last_prune: Instant::now(),
            }),
            verifications: Semaphore::new(MAX_CONCURRENT_VERIFICATIONS),
            dummy_hash,
            trust_proxy,
        }
    }

    pub fn client_ip(&self, peer: SocketAddr, headers: &HeaderMap) -> IpAddr {
        let forwarded = self
            .trust_proxy
            .then(|| headers.get_all("x-forwarded-for").iter().next_back())
            .flatten()
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit(',').next())
            .and_then(|v| v.trim().parse().ok());
        forwarded.unwrap_or(peer.ip())
    }

    pub fn check(&self, ip: IpAddr) -> Result<(), Duration> {
        self.check_at(ip, Instant::now())
    }

    fn check_at(&self, ip: IpAddr, now: Instant) -> Result<(), Duration> {
        let mut attempts = self.attempts.lock().unwrap_or_else(|e| e.into_inner());

        if attempts.by_ip.len() >= PRUNE_THRESHOLD
            && now.duration_since(attempts.last_prune) >= WINDOW
        {
            attempts
                .by_ip
                .retain(|_, (start, _)| now.duration_since(*start) < WINDOW);
            attempts.last_prune = now;
        }

        let (start, count) = attempts.by_ip.entry(bucket(ip)).or_insert((now, 0));
        let elapsed = now.duration_since(*start);
        if elapsed >= WINDOW {
            (*start, *count) = (now, 0);
        } else if *count >= MAX_ATTEMPTS {
            return Err(WINDOW - elapsed);
        }
        *count += 1;
        Ok(())
    }
}

fn bucket(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v6) => Ipv6Addr::from_bits(v6.to_bits() & (u128::MAX << 64)).into(),
        v4 => v4,
    }
}
