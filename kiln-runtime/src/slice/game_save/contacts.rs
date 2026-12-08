//! Logical delivered-contact history, independent of transient solver caches.
use super::SliceHost;

const MAX_PAIRS: usize = 65_536;

pub(super) fn validate(pairs: &[(String, String)]) -> Result<(), String> {
    if pairs.len() > MAX_PAIRS {
        return Err("Saved collision pair limit exceeded".into());
    }
    for (index, (a, b)) in pairs.iter().enumerate() {
        if a.is_empty()
            || b.is_empty()
            || a.len() > 256
            || b.len() > 256
            || a >= b
            || (index > 0 && pairs[index - 1] >= pairs[index])
        {
            return Err(
                "Saved collision pairs require sorted unique canonical IDs of 1..256 bytes".into(),
            );
        }
    }
    Ok(())
}

pub(super) fn capture(host: &SliceHost) -> Result<Vec<(String, String)>, String> {
    #[cfg(feature = "physics")]
    let pairs: Vec<(String, String)> = host
        .physics
        .as_ref()
        .map(|p| p.active_pairs.iter().take(MAX_PAIRS + 1).cloned().collect())
        .unwrap_or_default();
    #[cfg(not(feature = "physics"))]
    let pairs: Vec<(String, String)> = {
        let _ = host;
        Vec::new()
    };
    validate(&pairs)?;
    Ok(pairs)
}

pub(super) fn restore(host: &mut SliceHost, pairs: &[(String, String)]) -> Result<(), String> {
    validate(pairs)?;
    #[cfg(feature = "physics")]
    if let Some(physics) = host.physics.as_mut() {
        physics.active_pairs = pairs.iter().cloned().collect();
        return Ok(());
    }
    let _ = host;
    if pairs.is_empty() {
        Ok(())
    } else {
        Err("Saved collision history requires physics support".into())
    }
}

#[cfg(all(test, not(feature = "physics")))]
mod tests {
    use super::*;
    #[test]
    fn contact_history_refuses_restoration_without_physics() {
        let mut session = crate::SliceSession::new("").unwrap();
        assert!(restore(session.host_mut(), &[("a".into(), "b".into())])
            .unwrap_err()
            .contains("requires physics"));
        restore(session.host_mut(), &[]).unwrap();
    }
}
