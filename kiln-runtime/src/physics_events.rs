//! Per-step sensor reports for crossings absent from the ordinary overlap sets.
use rapier2d::prelude::*;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Mutex,
};

pub(crate) type SourcePair = (String, String);

pub(crate) struct SensorEvents<'a> {
    sources: &'a HashMap<RigidBodyHandle, String>,
    pairs: Mutex<BTreeMap<SourcePair, u8>>,
}

impl<'a> SensorEvents<'a> {
    pub(crate) fn new(sources: &'a HashMap<RigidBodyHandle, String>) -> Self {
        Self {
            sources,
            pairs: Mutex::new(BTreeMap::new()),
        }
    }

    pub(crate) fn crossings(self) -> BTreeSet<SourcePair> {
        self.pairs
            .into_inner()
            .unwrap_or_else(|e| e.into_inner())
            .into_iter()
            .filter_map(|(pair, flags)| (flags == 3).then_some(pair))
            .collect()
    }
}

impl EventHandler for SensorEvents<'_> {
    fn handle_collision_event(
        &self,
        _bodies: &RigidBodySet,
        colliders: &ColliderSet,
        event: CollisionEvent,
        _contact_pair: Option<&ContactPair>,
    ) {
        if !event.sensor() || event.removed() {
            return;
        }
        let source = |handle| {
            colliders
                .get(handle)
                .and_then(Collider::parent)
                .and_then(|body| self.sources.get(&body))
        };
        let (Some(a), Some(b)) = (source(event.collider1()), source(event.collider2())) else {
            return;
        };
        if a == b {
            return;
        }
        let pair = if a < b {
            (a.clone(), b.clone())
        } else {
            (b.clone(), a.clone())
        };
        let flag = if event.started() { 1 } else { 2 };
        *self
            .pairs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(pair)
            .or_default() |= flag;
    }

    fn handle_contact_force_event(
        &self,
        _dt: f32,
        _bodies: &RigidBodySet,
        _colliders: &ColliderSet,
        _contact_pair: &ContactPair,
        _total_force_magnitude: f32,
    ) {
    }

    fn handle_soft_body_tear_event(&self, _soft_bodies: &SoftBodySet, _event: &SoftBodyTearEvent) {}
}
