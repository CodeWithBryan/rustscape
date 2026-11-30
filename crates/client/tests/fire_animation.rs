//! Why a lit fire needs its sequence's frames: the fire (location 2732,
//! model 2260, sequence 475) has flame faces whose texture (110) is opaque
//! and whose model alpha is 0, so the unanimated model draws them solid. The
//! transparency comes from the sequence's alpha transforms (base type 5).
//! A client that has the sequence but not its frames draws the bind model,
//! which is what the visual client did for a fire a packet adds (see
//! `game::cycle::wanted_sequences`).
//!
//! Reads `assets/cache`; without it the test passes having verified nothing.
//! The posed alphas come from `location::animate`, the client's port of the
//! GL animation: this is a regression test, not a JVM differential.
use rs09_client::{
    animation::{Base, Frame, Sequence},
    cache_pack::Source,
    interaction::LocationType,
    model::Model,
    texture,
};
use std::{collections::BTreeMap, path::PathBuf};

const FIRE: u32 = 2732;
const FLAME_TEXTURE: i32 = 110;

#[test]
fn fire_flames_are_translucent_only_through_the_sequence() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/cache");
    if !root.is_dir() {
        eprintln!("assets/cache absent: the fire animation verified nothing");
        return;
    }
    let source = Source::open(&root).unwrap();
    let locations = source.archive(16).unwrap();
    let data = locations
        .file(FIRE >> 8, FIRE & 255, [0; 4])
        .unwrap()
        .unwrap();
    let (kind, visual, _) = LocationType::decode_with_visual(&data).unwrap();
    assert_eq!(kind.name, "Fire");
    assert_eq!(visual.models, [2260]);
    assert_eq!(visual.animation, 475);

    let materials = texture::materials(
        &source
            .archive(26)
            .unwrap()
            .file(0, 0, [0; 4])
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    let flame = materials[FLAME_TEXTURE as usize].as_ref().unwrap();
    // Opaque, so `GlModel` does not count the flames as transparent; unlit.
    assert!(flame.opaque);
    assert_eq!(flame.material_type, 6);

    let model = Model::decode(
        &source
            .archive(7)
            .unwrap()
            .file(2260, 0, [0; 4])
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    let flames: Vec<_> = (0..model.faces.len())
        .filter(|&i| model.textures[i] == FLAME_TEXTURE)
        .collect();
    assert_eq!(flames.len(), 158);
    assert!(flames.iter().all(|&i| model.alpha[i] == 0), "bind model");

    let seq_id = visual.animation as u32;
    let seq = Sequence::decode(
        &source
            .archive(20)
            .unwrap()
            .file(seq_id >> 7, seq_id & 127, [0; 4])
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(seq.frames.len(), 64);
    assert_eq!(seq.replay_offset, Some(64));
    let frames = source.archive(0).unwrap();
    let bases = source.archive(1).unwrap();
    let id = seq.frames[0];
    let raw = frames.file(id >> 16, id & 65535, [0; 4]).unwrap().unwrap();
    let base_id = u16::from_be_bytes([raw[0], raw[1]]);
    let base = Base::decode(
        base_id,
        &bases.file(u32::from(base_id), 0, [0; 4]).unwrap().unwrap(),
    )
    .unwrap();
    let frame = Frame::decode(&raw, &base).unwrap();
    let pose = rs09_client::location::animate(&model, 0, &seq, &base, &frame, None, 0, 0);
    let mut alphas = BTreeMap::new();
    for &i in &flames {
        *alphas.entry(pose.alpha[i]).or_insert(0) += 1;
    }
    assert_eq!(
        alphas.into_iter().collect::<Vec<_>>(),
        [(64, 16), (112, 16), (128, 64), (192, 30), (255, 32)]
    );
}
