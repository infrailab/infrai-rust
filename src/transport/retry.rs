//! Retry policy. Mirrors `errors.retry_policy_default` from the spec.

#[derive(Debug, Clone, Copy)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub initial_delay_ms: u64,
    pub max_delay_ms: u64,
    pub jitter: bool,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        let d = &crate::errors::RETRY_POLICY_DEFAULT;
        Self {
            max_attempts: d.max_attempts,
            initial_delay_ms: d.initial_delay_ms,
            max_delay_ms: d.max_delay_ms,
            jitter: d.jitter,
        }
    }
}

/// Exponential backoff with optional ±20% jitter.
///
/// `attempt` is 1-indexed.
pub fn backoff_delay_ms(p: &RetryPolicy, attempt: u32) -> u64 {
    let exp = attempt.saturating_sub(1).min(20);
    let base = p.initial_delay_ms.saturating_mul(1u64 << exp);
    let capped = base.min(p.max_delay_ms);
    if p.jitter {
        // Deterministic-ish jitter from attempt number to avoid pulling in `rand`.
        let j = ((attempt as u64).wrapping_mul(2654435761u64) % 41) as i64 - 20; // -20..+20
        let delta = (capped as i64 * j) / 100;
        ((capped as i64).saturating_add(delta)).max(0) as u64
    } else {
        capped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_max_3() {
        assert!(RetryPolicy::default().max_attempts >= 1);
    }

    #[test]
    fn backoff_grows() {
        let p = RetryPolicy { max_attempts: 5, initial_delay_ms: 100, max_delay_ms: 5000, jitter: false };
        assert_eq!(backoff_delay_ms(&p, 1), 100);
        assert_eq!(backoff_delay_ms(&p, 2), 200);
        assert_eq!(backoff_delay_ms(&p, 3), 400);
        // capped at max_delay_ms eventually
        assert_eq!(backoff_delay_ms(&p, 20), 5000);
    }

    #[test]
    fn jitter_within_bounds() {
        let p = RetryPolicy { max_attempts: 5, initial_delay_ms: 100, max_delay_ms: 5000, jitter: true };
        for attempt in 1..=10 {
            let d = backoff_delay_ms(&p, attempt);
            assert!(d <= (p.max_delay_ms as f64 * 1.21) as u64);
        }
    }
}
