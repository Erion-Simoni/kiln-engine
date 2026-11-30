//! Bounded polygon storage with plain point-array serialization.
use serde::{de::Error, Deserialize, Deserializer, Serialize, Serializer};

/// Maximum vertices in an authored convex collider.
pub const MAX_POLYGON_VERTICES: usize = 16;
/// Bound local coordinates to keep hull arithmetic within the solver's range.
pub const MAX_POLYGON_COORDINATE: f32 = 1_000_000.0;

/// Strict convex boundary in either winding, serialized as an ordinary point list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolygonVertices {
    points: [[f32; 2]; MAX_POLYGON_VERTICES],
    count: u8,
}
impl PolygonVertices {
    /// Validate a simple, strictly convex boundary without changing vertex order.
    pub fn new(points: &[[f32; 2]]) -> Result<Self, String> {
        if !(3..=MAX_POLYGON_VERTICES).contains(&points.len()) {
            return Err("Convex polygon needs 3..16 vertices".into());
        }
        if points
            .iter()
            .flatten()
            .any(|v| !v.is_finite() || v.abs() > MAX_POLYGON_COORDINATE)
        {
            return Err("Polygon coordinates must be finite and within +/-1,000,000".into());
        }
        let cross = |a: [f32; 2], b: [f32; 2], p: [f32; 2]| {
            (f64::from(b[0]) - f64::from(a[0])) * (f64::from(p[1]) - f64::from(a[1]))
                - (f64::from(b[1]) - f64::from(a[1])) * (f64::from(p[0]) - f64::from(a[0]))
        };
        let orientation = cross(points[0], points[1], points[2]);
        for i in 0..points.len() {
            let next = (i + 1) % points.len();
            for (j, p) in points.iter().enumerate() {
                if j == i || j == next {
                    continue;
                }
                let side = cross(points[i], points[next], *p);
                if side == 0.0 || orientation == 0.0 || side.signum() != orientation.signum() {
                    return Err("Polygon must be strictly convex without duplicate, crossing or collinear vertices".into());
                }
            }
        }
        let mut storage = [[0.0; 2]; MAX_POLYGON_VERTICES];
        storage[..points.len()].copy_from_slice(points);
        Ok(Self {
            points: storage,
            count: points.len() as u8,
        })
    }
    /// Authored vertices only, excluding unused storage.
    pub fn as_slice(&self) -> &[[f32; 2]] {
        &self.points[..usize::from(self.count)]
    }
}
impl Default for PolygonVertices {
    fn default() -> Self {
        Self::new(&[[-16.0, -16.0], [16.0, -16.0], [0.0, 16.0]])
            .expect("constant triangle is convex")
    }
}
impl Serialize for PolygonVertices {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.as_slice().serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for PolygonVertices {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Points;
        impl<'de> serde::de::Visitor<'de> for Points {
            type Value = PolygonVertices;
            fn expecting(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                fmt.write_str("3..16 convex polygon vertices")
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, A::Error> {
                let mut points = Vec::with_capacity(MAX_POLYGON_VERTICES);
                while let Some(point) = seq.next_element::<[f32; 2]>()? {
                    if points.len() == MAX_POLYGON_VERTICES {
                        return Err(A::Error::custom("At most 16 polygon vertices"));
                    }
                    points.push(point);
                }
                PolygonVertices::new(&points).map_err(A::Error::custom)
            }
        }
        deserializer.deserialize_seq(Points)
    }
}
