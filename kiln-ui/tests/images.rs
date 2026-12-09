use kiln_core::{ui::*, Project};
use kiln_render::TextureId;
use kiln_ui::authored::{
    images::MAX_UI_IMAGE_BYTES, UiFonts, UiImages, UiInput, UiRuntime, UiValue, UiViewport,
};
fn png(w: u32, h: u32) -> Vec<u8> {
    use image::ImageEncoder;
    let rgba = vec![255; (w * h * 4) as usize];
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(&rgba, w, h, image::ExtendedColorType::Rgba8)
        .unwrap();
    bytes
}
fn doc() -> UiDocument {
    let mut d = UiDocument {
        reference_size: [100.0, 100.0],
        initial_screen: "menu".into(),
        ..Default::default()
    };
    d.images.insert(
        "full".into(),
        UiImage {
            path: "art.png".into(),
            ..Default::default()
        },
    );
    d.images.insert(
        "right".into(),
        UiImage {
            path: "art.png".into(),
            uv: [0.5, 0.0, 1.0, 1.0],
        },
    );
    let image = UiWidget {
        id: "icon".into(),
        kind: UiKind::Image,
        image: "full".into(),
        text: String::new(),
        color: [1.0; 4],
        layout: UiLayout {
            offset: [10.0, 20.0],
            size: [80.0, 80.0],
            ..Default::default()
        },
        ..Default::default()
    };
    d.screens.insert(
        "menu".into(),
        UiScreen {
            widgets: vec![image],
            ..Default::default()
        },
    );
    d
}
fn bank(d: &UiDocument) -> UiImages {
    UiImages::load(d, |_| Ok(png(4, 2)), |_, _, _| TextureId(7)).unwrap()
}
fn viewport() -> UiViewport {
    UiViewport::new([0.0, 0.0, 100.0, 100.0], [100.0, 100.0])
}
#[test]
fn image_model_roundtrips_and_refuses_invalid_paths_uvs_references_and_counts() {
    let d = doc();
    d.validate().unwrap();
    let p = Project {
        ui: d,
        ..Default::default()
    };
    assert_eq!(Project::from_toml(&p.to_toml().unwrap()).unwrap().ui, p.ui);
    for path in [
        "/root.png",
        "../root.png",
        "art/../root.png",
        "a\\b.png",
        "https://host/a.png",
        ".hidden/a.png",
        "a//b.png",
        "",
    ] {
        let mut d = doc();
        d.images.get_mut("full").unwrap().path = path.into();
        assert!(d.validate().is_err(), "{path}");
    }
    for uv in [
        [f32::NAN, 0.0, 1.0, 1.0],
        [0.0, 0.0, 0.0, 1.0],
        [-0.1, 0.0, 1.0, 1.0],
        [0.0, 0.0, 1.1, 1.0],
    ] {
        let mut d = doc();
        d.images.get_mut("full").unwrap().uv = uv;
        assert!(d.validate().is_err());
    }
    let mut d = doc();
    d.screens.get_mut("menu").unwrap().widgets[0].image = "missing".into();
    assert!(d.validate().is_err());
    let mut d = doc();
    d.screens.get_mut("menu").unwrap().widgets[0].action = UiAction::Close;
    assert!(d.validate().is_err());
    let mut d = doc();
    for i in 0..65 {
        d.images.insert(
            format!("img{i}"),
            UiImage {
                path: "art.png".into(),
                ..Default::default()
            },
        );
    }
    assert!(d.validate().is_err());
}
#[test]
fn bank_preflights_all_sources_before_upload_and_deduplicates_named_regions() {
    let d = doc();
    let mut reads = 0;
    let mut uploads = 0;
    let images = UiImages::load(
        &d,
        |_| {
            reads += 1;
            Ok(png(4, 2))
        },
        |_, size, rgba| {
            uploads += 1;
            assert_eq!(size, [4, 2]);
            assert_eq!(rgba.len(), 32);
            TextureId(7)
        },
    )
    .unwrap();
    assert_eq!((reads, uploads), (1, 1));
    assert_eq!(
        images.get("full").unwrap().texture,
        images.get("right").unwrap().texture
    );
    assert_eq!(images.get("right").unwrap().uv, [0.5, 0.0, 1.0, 1.0]);
    let mut d = doc();
    d.images.insert(
        "bad".into(),
        UiImage {
            path: "bad.png".into(),
            ..Default::default()
        },
    );
    let mut uploads = 0;
    assert!(UiImages::load(
        &d,
        |path| if path == "bad.png" {
            Err("missing".into())
        } else {
            Ok(png(4, 2))
        },
        |_, _, _| {
            uploads += 1;
            TextureId(7)
        }
    )
    .is_err());
    assert_eq!(uploads, 0);
}
#[test]
fn encoded_dimensions_decode_and_aggregate_limits_refuse_without_upload() {
    for bytes in [
        b"invalid PNG".to_vec(),
        vec![0; MAX_UI_IMAGE_BYTES + 1],
        png(4097, 1),
    ] {
        let mut uploads = 0;
        assert!(UiImages::load(
            &doc(),
            |_| Ok(bytes.clone()),
            |_, _, _| {
                uploads += 1;
                TextureId(7)
            }
        )
        .is_err());
        assert_eq!(uploads, 0);
    }
    let bytes = png(4096, 2048);
    let mut d = doc();
    for i in 0..3 {
        d.images.insert(
            format!("large{i}"),
            UiImage {
                path: format!("large{i}.png"),
                ..Default::default()
            },
        );
    }
    let mut uploads = 0;
    let error = UiImages::load(
        &d,
        |path| {
            Ok(if path == "art.png" {
                png(4, 2)
            } else {
                bytes.clone()
            })
        },
        |_, _, _| {
            uploads += 1;
            TextureId(7)
        },
    )
    .err()
    .unwrap();
    assert!(error.contains("64 MiB"), "{error}");
    assert_eq!(uploads, 0);
}
#[test]
fn contain_cover_stretch_and_parent_clipping_preserve_geometry_and_uv() {
    for (fit, size, uv) in [
        (UiImageFit::Contain, [80.0, 40.0], [0.0, 0.0, 1.0, 1.0]),
        (UiImageFit::Cover, [80.0, 80.0], [0.25, 0.0, 0.75, 1.0]),
        (UiImageFit::Stretch, [80.0, 80.0], [0.0, 0.0, 1.0, 1.0]),
    ] {
        let mut d = doc();
        d.screens.get_mut("menu").unwrap().widgets[0].image_fit = fit;
        let images = bank(&d);
        let ui = UiRuntime::new(&d, "main").unwrap();
        let q = ui.draw_with_images(&UiFonts::default(), &images, viewport());
        assert_eq!(q.len(), 1);
        assert_eq!(q[0].instance.size, size);
        assert_eq!(q[0].instance.uv_rect, uv);
        assert_eq!(q[0].instance.position, [50.0, 60.0]);
    }
    let mut d = doc();
    let w = &mut d.screens.get_mut("menu").unwrap().widgets[0];
    w.parent = "parent".into();
    w.layout.offset = [0.0, 0.0];
    w.image_fit = UiImageFit::Cover;
    d.screens.get_mut("menu").unwrap().widgets.push(UiWidget {
        id: "parent".into(),
        kind: UiKind::Panel,
        text: String::new(),
        layout: UiLayout {
            offset: [0.0, 0.0],
            size: [50.0, 50.0],
            ..Default::default()
        },
        ..Default::default()
    });
    let images = bank(&d);
    let ui = UiRuntime::new(&d, "main").unwrap();
    let q = ui.draw_with_images(&UiFonts::default(), &images, viewport());
    let q = q.iter().find(|q| q.texture == TextureId(7)).unwrap();
    assert_eq!(q.instance.size, [50.0, 50.0]);
    assert_eq!(q.instance.uv_rect, [0.25, 0.0, 0.5625, 0.625]);
}
#[test]
fn script_swaps_snapshots_legacy_defaults_and_invalid_restore_keep_named_ids() {
    let mut ui = UiRuntime::new(&doc(), "main").unwrap();
    assert!(ui.set_value("icon", UiValue::Text("right".into())));
    assert!(!ui.set_value("icon", UiValue::Text("missing".into())));
    assert!(!ui.set_value("icon", UiValue::Number(1.0)));
    assert_eq!(ui.value("icon"), Some(UiValue::Text("right".into())));
    assert!(ui
        .update(UiInput::default(), [100.0, 100.0])
        .unwrap()
        .is_empty());
    let saved = ui.snapshot();
    let mut loaded = UiRuntime::new(&doc(), "main").unwrap();
    loaded.restore_snapshot(&saved).unwrap();
    assert_eq!(loaded.value("icon"), Some(UiValue::Text("right".into())));
    let before = loaded.snapshot();
    let mut invalid = saved.clone();
    invalid.widgets.get_mut("menu").unwrap()[0].image = Some("missing".into());
    assert!(loaded.restore_snapshot(&invalid).is_err());
    assert_eq!(loaded.snapshot(), before);
    let mut old = saved;
    old.widgets.get_mut("menu").unwrap()[0].image = None;
    let mut legacy = UiRuntime::new(&doc(), "main").unwrap();
    legacy.restore_snapshot(&old).unwrap();
    assert_eq!(legacy.value("icon"), Some(UiValue::Text("full".into())));
}
#[test]
fn empty_slots_are_blank_missing_banks_are_visible_and_images_remain_decorative() {
    let mut d = doc();
    let mut ui = UiRuntime::new(&d, "main").unwrap();
    assert_eq!(ui.draw(&UiFonts::default(), viewport()).len(), 4);
    assert!(ui.set_value("icon", UiValue::Text(String::new())));
    assert!(ui.draw(&UiFonts::default(), viewport()).is_empty());
    d.screens.get_mut("menu").unwrap().widgets.insert(
        0,
        UiWidget {
            id: "behind".into(),
            text: String::new(),
            layout: UiLayout {
                offset: [10.0, 20.0],
                size: [80.0, 80.0],
                ..Default::default()
            },
            ..Default::default()
        },
    );
    let mut ui = UiRuntime::new(&d, "main").unwrap();
    assert_eq!(ui.focused(), Some("behind"));
    let events = ui
        .update(
            UiInput {
                pointer: Some([50.0, 50.0]),
                pointer_events: vec![(Some([50.0, 50.0]), true), (Some([50.0, 50.0]), false)],
                ..Default::default()
            },
            [100.0, 100.0],
        )
        .unwrap();
    assert_eq!(events[0].widget, "behind");
}
#[test]
fn extreme_crop_geometry_stays_finite_and_tint_disabled_alpha_is_shared() {
    let mut d = doc();
    d.images.get_mut("full").unwrap().uv = [0.0, 0.0, f32::MIN_POSITIVE, 1.0];
    for fit in [UiImageFit::Contain, UiImageFit::Cover, UiImageFit::Stretch] {
        let w = &mut d.screens.get_mut("menu").unwrap().widgets[0];
        w.image_fit = fit;
        w.enabled = false;
        w.color = [0.5, 0.25, 0.75, 0.5];
        let ui = UiRuntime::new(&d, "main").unwrap();
        for q in ui.draw_with_images(&UiFonts::default(), &bank(&d), viewport()) {
            assert!(q
                .instance
                .position
                .iter()
                .chain(&q.instance.size)
                .chain(&q.instance.uv_rect)
                .all(|v| v.is_finite()));
            assert_eq!(q.instance.color, [0.5, 0.25, 0.75, 0.2]);
        }
    }
}
