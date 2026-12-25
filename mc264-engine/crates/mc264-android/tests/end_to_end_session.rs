use mc264_android::{InputEvent, Mc264EngineSession};
use mc264_audio::{PcmRingBuffer, mix_mono_into_stereo};
use mc264_core::Identifier;
use mc264_entity::{
    BrittleIceBlock, CombatState, FrostbiteAction, FrostbiteAi, ICE_BALL_BASE_DAMAGE,
};
use mc264_registry::TagRegistry;
use mc264_render::{
    FogUniforms, Frustum, Lightmap16x16, MaliG52Config, MaliG52SinglePassPlan, RenderStage,
    SectionSnapshot, compute_section_visibility, greedy_mesh_top_faces,
};
use mc264_ui::{HudState, title_screen_banner};
use mc264_world::{ChunkStatus, LevelDat, NbtCompound, NbtTag, WorldStorage, generate_overworld_chunk};

#[test]
fn full_mc264_headless_session_end_to_end_pipeline() {
    let tmp_dir = std::env::temp_dir().join("mc264_e2e_session_test");
    let _ = std::fs::remove_dir_all(&tmp_dir);

    let storage = WorldStorage::open_or_create(&tmp_dir).expect("create world storage");
    let mut level_dat = LevelDat::new_26_4("E2E Deep Freeze", 264_5136);
    level_dat.save_atomic(storage.root()).expect("save level.dat");

    let mut session = Mc264EngineSession::new();
    session.on_surface_created();
    assert!(session.surface_ready);
    assert!(title_screen_banner().contains("26.4"));

    let chunk = generate_overworld_chunk(0, 0, 264_5136);
    assert_eq!(chunk.status, ChunkStatus::Full);
    session.loaded_chunks.push(chunk);

    let mut snap = SectionSnapshot::new();
    for z in 0..16 {
        for x in 0..16 {
            snap.set(x, 0, z, 1);
        }
    }
    let greedy = greedy_mesh_top_faces(&snap);
    assert_eq!(greedy.quad_count, 1);
    let vis = compute_section_visibility(&snap);
    assert!(vis.is_visible(mc264_render::Face::PosY, mc264_render::Face::PosX));

    let frustum = Frustum::from_view_proj([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);
    assert!(frustum.intersects_aabb([-0.5, -0.5, -0.5], [0.5, 0.5, 0.5]));
    let fog = FogUniforms::ice_caves(96.0);
    let lm = Lightmap16x16::generate(1.0, 0.04, 0.5);
    assert!(fog.end > fog.start && lm.sample_rgba(15, 15)[0] > 0);

    let mut plan = MaliG52SinglePassPlan::new(MaliG52Config::HELIO_G85_DEFAULT);
    plan.push(RenderStage::SkyAndOccluder, 3, 3);
    plan.push(
        RenderStage::OpaqueChunks,
        greedy.vertices.len() as u32,
        (greedy.quad_count * 6) as u32,
    );

    assert!(session.input_ring.push(InputEvent::Key { key_code: 87, pressed: true }));
    assert!(session.step_tick());
    assert!(session.step_tick());

    assert_eq!(
        FrostbiteAi::decide_action(10.0),
        FrostbiteAction::ThrowIceBall {
            base_damage: ICE_BALL_BASE_DAMAGE,
        }
    );
    let mut victim = CombatState::new(20.0);
    let _ = victim.tick_freezing_effect(true, false);
    let empty_tags = TagRegistry::default();
    let mut ice = BrittleIceBlock::default();
    assert!(ice.step_on(&Identifier::parse("minecraft:player").unwrap(), &empty_tags));

    let mut hud = HudState::default();
    hud.frozen_ticks = victim.frozen_ticks;
    hud.emit_hud_quads(&mut session.ui, 1280.0, 720.0);
    plan.push(
        RenderStage::HudAndUi,
        (session.ui.quads.len() * 4) as u32,
        (session.ui.quads.len() * 6) as u32,
    );
    plan.sort_for_single_pass_fpk();
    assert_eq!(plan.draws.len(), 3);

    let mut audio_ring = PcmRingBuffer::new();
    let mut stereo = [[0.0f32; 2]; 8];
    mix_mono_into_stereo(&[0.25; 8], 1.0, 1.0, &mut stereo);
    for f in stereo {
        assert!(audio_ring.push_frame(f[0], f[1]));
    }

    level_dat.day_time = 100;
    level_dat.save_atomic(storage.root()).unwrap();
    let mut ent = NbtCompound::new();
    ent.insert("DataVersion".into(), NbtTag::Int(5136));
    storage.save_entity_chunk(0, 0, &ent).unwrap();

    let reloaded = LevelDat::load(storage.root()).unwrap();
    assert_eq!(reloaded.data_version, 5136);
    assert_eq!(reloaded.day_time, 100);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}
