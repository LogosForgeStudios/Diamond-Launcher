use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use horizon_shaders::{
    GameInputs, GbuffersInputs, GeometryInputs, Macros, Pack, Parts, Target, dimension_folder,
    discover, load_post, preprocess, read_properties, translate_composite,
};

fn validate_and_emit_spirv(name: &str, module: &naga::Module) -> Result<(), String> {
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(module)
    .map_err(|e| format!("{name}: validate: {e}"))?;
    let Some(entry) = module.entry_points.first() else {
        return Ok(());
    };
    let options = naga::back::spv::Options {
        lang_version: (1, 3),
        flags: naga::back::spv::WriterFlags::LABEL_VARYINGS
            | naga::back::spv::WriterFlags::FORCE_POINT_SIZE,
        bounds_check_policies: naga::proc::BoundsCheckPolicies {
            index: naga::proc::BoundsCheckPolicy::Restrict,
            buffer: naga::proc::BoundsCheckPolicy::Restrict,
            image_load: naga::proc::BoundsCheckPolicy::Restrict,
            binding_array: naga::proc::BoundsCheckPolicy::Unchecked,
        },
        force_loop_bounding: true,
        ..Default::default()
    };
    let pipeline = naga::back::spv::PipelineOptions {
        shader_stage: entry.stage,
        entry_point: entry.name.clone(),
    };
    naga::back::spv::write_vec(module, &info, &options, Some(&pipeline))
        .map(drop)
        .map_err(|e| format!("{name}: spv: {e}"))
}

fn mock_inputs() -> GameInputs {
    let terrain = GbuffersInputs {
        declarations: "layout(location = 0) in vec3 hz_v_pos;".into(),
        body: "    hz_Vertex = vec4(hz_v_pos, 1.0);\n    hz_Color = vec4(1.0);\n".into(),
        attributes: vec![
            ("mc_Entity".into(), "vec4(-1.0)".into()),
            ("mc_chunkFade".into(), "1.0".into()),
        ],
        ..Default::default()
    };
    GameInputs {
        terrain: Some(terrain.clone()),
        sky: Some(terrain.clone()),
        celestial: Some(terrain.clone()),
        entities: Some(terrain.clone()),
        clouds: Some(terrain.clone()),
        weather: Some(terrain.clone()),
        lines: Some(terrain.clone()),
        hand: Some(GbuffersInputs {
            item_id_declared: true,
            ..terrain.clone()
        }),
        terrain_parts: Some([terrain.clone(), terrain.clone()]),
        terrain_one_pass: Some(GbuffersInputs {
            parts: Some(Parts {
                solid: "hz_v_pos.x > 0.0".into(),
                cutout_alpha_test: None,
            }),
            ..terrain.clone()
        }),
        terrain_geometry: Some(GeometryInputs {
            inputs: GbuffersInputs {
                declarations: format!(
                    "layout(set = 3, binding = 1) readonly buffer HzVertices {{ uint hz_vertices[]; }};\n{}",
                    terrain.declarations
                ),
                ..terrain.clone()
            },
            pull: "        hz_v_pos = uintBitsToFloat(uvec3(hz_vertices[hz_vertex_index * 6u], \
                   hz_vertices[hz_vertex_index * 6u + 1u], hz_vertices[hz_vertex_index * 6u + 2u]));\n"
                .into(),
            index: "uint(@)".into(),
        }),
        entity_geometry: Some(GeometryInputs {
            inputs: GbuffersInputs {
                declarations: format!(
                    "layout(set = 1, binding = 0) readonly buffer HzEntityVertices {{ uint hz_entity_vertices[]; }};\n{}",
                    terrain.declarations
                ),
                ..terrain.clone()
            },
            pull: "        hz_v_pos = uintBitsToFloat(uvec3(hz_entity_vertices[hz_vertex_index * 11u], \
                   hz_entity_vertices[hz_vertex_index * 11u + 1u], hz_entity_vertices[hz_vertex_index * 11u + 2u]));\n"
                .into(),
            index: "uint(@)".into(),
        }),
    }
}

#[test]
fn corpus_six_pack_translation_and_spirv_validation() {
    let dir_str = match std::env::var("HORIZON_TEST_SHADER_PACKS") {
        Ok(val) if !val.is_empty() => val,
        _ => return,
    };
    let dir = Path::new(&dir_str);
    let mut found = discover(dir);
    found.retain(|f| f.problem.is_none());
    found.sort_by(|a, b| a.name.cmp(&b.name));
    assert!(!found.is_empty(), "no packs under {}", dir.display());

    let inputs = mock_inputs();
    let mut total_composite_ok = 0usize;
    let mut total_composite_fail = 0usize;
    let mut total_modules_ok = 0usize;
    let mut total_modules_fail = 0usize;
    let mut total_skipped = 0usize;

    println!("| Pack | Composite OK/Fail | Dim Modules OK/Fail | Skipped | Time (ms) |");
    println!("|---|---:|---:|---:|---:|");

    for entry in &found {
        let start = Instant::now();
        let pack = Pack::open(&entry.path).unwrap();
        let mut macros = Macros::standard();
        macros.define_renderer(4);
        let (shaders, _feature_notes) = read_properties(&pack, &mut macros);
        macros.define_iris_features(&shaders);

        let mut comp_ok = 0usize;
        let mut comp_fail = 0usize;
        let mut failures: Vec<String> = Vec::new();
        for folder in ["", "world0", "world-1", "world1"] {
            for file in pack.list(folder) {
                let Some(name) = file.strip_suffix(".fsh") else {
                    continue;
                };
                let is_comp = [
                    "composite",
                    "deferred",
                    "final",
                    "prepare",
                    "begin",
                    "shadowcomp",
                ]
                .iter()
                .any(|p| {
                    name.strip_prefix(p)
                        .is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()))
                });
                let path = |ext: &str| {
                    if folder.is_empty() {
                        format!("{name}.{ext}")
                    } else {
                        format!("{folder}/{name}.{ext}")
                    }
                };
                if !is_comp || !pack.exists(&path("vsh")) {
                    continue;
                }
                let target = if name == "final" {
                    Target::Window
                } else {
                    Target::Buffers
                };
                let v = preprocess(&pack, &path("vsh"), &macros);
                let f = preprocess(&pack, &path("fsh"), &macros);
                match translate_composite(&v, &f, target) {
                    Ok(prog) => {
                        let mut ok = true;
                        for (stage_name, m) in [
                            (format!("{} vertex", path("vsh")), &prog.vertex),
                            (format!("{} fragment", path("fsh")), &prog.fragment),
                        ] {
                            if let Err(err) = validate_and_emit_spirv(&stage_name, m) {
                                ok = false;
                                failures.push(err);
                            }
                        }
                        if ok {
                            comp_ok += 1;
                        } else {
                            comp_fail += 1;
                        }
                    }
                    Err(errs) => {
                        comp_fail += 1;
                        let first = &errs[0];
                        failures.push(format!(
                            "{}: {}:{}: {}",
                            path("fsh"),
                            first.file,
                            first.line,
                            first.message
                        ));
                    }
                }
            }
        }

        let mut mod_ok = 0usize;
        let mut mod_fail = 0usize;
        let mut skipped = BTreeSet::new();
        for id in [0, -1, 1] {
            let folder = dimension_folder(&pack, id);
            let post = load_post(&pack, &folder, &shaders, &macros, &inputs);
            for note in &post.notes {
                if let Some(p) = note.strip_suffix(": skipped") {
                    skipped.insert(format!("{p}@{id}"));
                    failures.push(format!("dim {id} {note}"));
                }
            }
            let optional = [
                &post.terrain,
                &post.terrain_cutout,
                &post.water,
                &post.sky,
                &post.sky_textured,
                &post.entities,
                &post.block,
                &post.entities_translucent,
                &post.particles,
                &post.clouds,
                &post.weather,
                &post.hand,
                &post.shadow,
                &post.shadow_water,
                &post.shadow_entities,
                &post.shadow_block,
            ];
            for p in post
                .programs
                .iter()
                .chain(&post.shadow_comp)
                .chain(optional.into_iter().flatten())
            {
                if let Some(program) = &p.program {
                    for (stage_name, m) in [
                        (format!("dim{id}:{} vertex", p.name), &program.vertex),
                        (format!("dim{id}:{} fragment", p.name), &program.fragment),
                    ] {
                        match validate_and_emit_spirv(&stage_name, m) {
                            Ok(()) => mod_ok += 1,
                            Err(err) => {
                                mod_fail += 1;
                                failures.push(err);
                            }
                        }
                    }
                }
                for (cname, c) in &p.compute {
                    match validate_and_emit_spirv(&format!("dim{id}:{cname}"), &c.module) {
                        Ok(()) => mod_ok += 1,
                        Err(err) => {
                            mod_fail += 1;
                            failures.push(err);
                        }
                    }
                }
            }
        }

        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        println!(
            "| {} | {}/{} | {}/{} | {} | {:.0} |",
            entry.name,
            comp_ok,
            comp_fail,
            mod_ok,
            mod_fail,
            skipped.len(),
            elapsed_ms
        );
        for f in failures.iter().take(10) {
            println!("  FAIL [{}]: {f}", entry.name);
        }

        total_composite_ok += comp_ok;
        total_composite_fail += comp_fail;
        total_modules_ok += mod_ok;
        total_modules_fail += mod_fail;
        total_skipped += skipped.len();
    }

    println!(
        "TOTAL: composite={total_composite_ok} ok / {total_composite_fail} fail, modules={total_modules_ok} ok / {total_modules_fail} fail, skipped={total_skipped}"
    );
    assert_eq!(total_composite_fail, 0, "composite translation failures");
    assert_eq!(total_modules_fail, 0, "SPIR-V validation failures");
    assert_eq!(total_skipped, 0, "skipped dimension programs");
}
