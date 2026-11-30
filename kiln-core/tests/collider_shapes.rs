use kiln_core::physics_data::{
    validate_body, Collider2D, ColliderShape, PolygonVertices, RigidBody2D,
};

#[test]
fn polygons_accept_either_winding_and_roundtrip_as_plain_point_lists() {
    let points = [[-2.0, -1.0], [2.0, -1.0], [0.0, 3.0]];
    for mut ordered in [points.to_vec(), points.into_iter().rev().collect()] {
        let vertices = PolygonVertices::new(&ordered).unwrap();
        let json = serde_json::to_value(vertices).unwrap();
        assert_eq!(json, serde_json::to_value(&ordered).unwrap());
        assert_eq!(
            serde_json::from_value::<PolygonVertices>(json).unwrap(),
            vertices
        );
        ordered.push([0.0, 0.0]);
        assert!(PolygonVertices::new(&ordered).is_err());
    }
    let shape = ColliderShape::ConvexPolygon {
        vertices: PolygonVertices::new(&points).unwrap(),
    };
    let collider = Collider2D {
        shape,
        ..Default::default()
    };
    validate_body(&RigidBody2D::default(), &collider).unwrap();
    // Copy remains available to all existing ECS/component transaction callers.
    let copied = collider;
    assert_eq!(collider, copied);
}

#[test]
fn invalid_polygon_boundaries_and_oversized_lists_are_rejected() {
    for points in [
        vec![[0.0, 0.0], [1.0, 1.0]],
        vec![[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]],
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 0.0]],
        vec![[0.0, 0.0], [2.0, 0.0], [1.0, 0.5], [2.0, 2.0], [0.0, 2.0]],
        vec![[0.0, 0.0], [2.0, 2.0], [0.0, 2.0], [2.0, 0.0]],
        vec![[f32::NAN, 0.0], [1.0, 0.0], [0.0, 1.0]],
        vec![[f32::INFINITY, 0.0], [1.0, 0.0], [0.0, 1.0]],
        vec![[2_000_000.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        vec![[0.0, 0.0]; 17],
    ] {
        assert!(PolygonVertices::new(&points).is_err(), "{points:?}");
    }
    assert!(serde_json::from_str::<PolygonVertices>("[[0,0],[1,0],[0,1],[0,0]]").is_err());
    assert!(serde_json::from_str::<PolygonVertices>(
        &serde_json::to_string(&vec![[0.0; 2]; 17]).unwrap()
    )
    .is_err());
}

#[test]
fn capsule_dimensions_and_scaling_are_explicit_and_overflow_safe() {
    let cap = ColliderShape::Capsule {
        half_height: 2.0,
        radius: 1.0,
    };
    assert_eq!(
        cap.scaled([-2.0, 3.0]).unwrap(),
        ColliderShape::Capsule {
            half_height: 6.0,
            radius: 3.0
        }
    );
    assert!(ColliderShape::Capsule {
        half_height: 0.0,
        radius: 1.0
    }
    .validate()
    .is_ok());
    for (half_height, radius) in [
        (-1.0, 1.0),
        (1.0, 0.0),
        (f32::NAN, 1.0),
        (1.0, f32::INFINITY),
    ] {
        assert!(ColliderShape::Capsule {
            half_height,
            radius
        }
        .validate()
        .is_err());
    }
    assert!(cap.scaled([f32::MAX; 2]).is_err());
    assert!(ColliderShape::Rectangle {
        half_width: 2.0,
        half_height: 1.0
    }
    .scaled([f32::MAX; 2])
    .is_err());
    assert!(cap.scaled([0.0, 1.0]).is_err());
}

#[test]
fn signed_polygon_scaling_preserves_mirrored_points_and_serialized_components() {
    let shape = ColliderShape::ConvexPolygon {
        vertices: PolygonVertices::new(&[[-1.0, -1.0], [2.0, -1.0], [0.0, 1.0]]).unwrap(),
    };
    let ColliderShape::ConvexPolygon { vertices } = shape.scaled([-2.0, 3.0]).unwrap() else {
        panic!()
    };
    assert_eq!(
        vertices.as_slice(),
        &[[2.0, -3.0], [-4.0, -3.0], [-0.0, 3.0]]
    );
    let collider = Collider2D {
        shape,
        ..Default::default()
    };
    let text = toml::to_string(&collider).unwrap();
    let loaded: Collider2D = toml::from_str(&text).unwrap();
    assert_eq!(loaded, collider);
    assert!(!text.contains("count") && !text.contains("points"));
}
