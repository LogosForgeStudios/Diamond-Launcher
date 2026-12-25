use mc264_assets::{DecodedTexture, Mc264Jar};
use mc264_render::{MaliG52Config, SkylineAtlasPacker};
use std::path::Path;

#[test]
fn packs_real_26_4_block_textures_within_mali_g52_atlas_budget() {
    let default = "/tmp/mc264_research/client_26.4.jar";
    if !Path::new(default).is_file() {
        return;
    }
    let cfg = MaliG52Config::HELIO_G85_DEFAULT;
    assert!(cfg.within_tile_budget());
    assert_eq!(cfg.depth_clear_f32(), 0.0);

    let mut jar = Mc264Jar::open(default).expect("open 26.4 jar");
    let png_paths: Vec<String> = jar
        .list_prefix("assets/minecraft/textures/block/")
        .filter(|p| p.ends_with(".png"))
        .map(str::to_string)
        .collect();
    assert!(png_paths.len() > 1000);

    let mut packer = SkylineAtlasPacker::new(cfg.max_vanilla_atlas_dim, cfg.max_vanilla_atlas_dim, 2);
    let mut packed = 0usize;
    for path in png_paths.iter().take(256) {
        let bytes = jar.read_bytes(path).expect("read png");
        let tex = DecodedTexture::decode_png(path, &bytes).expect("decode png");
        if tex.width <= 64 && tex.height <= 64 {
            assert!(packer.insert(path.clone(), &tex).is_some(), "failed to pack {path}");
            packed += 1;
        }
    }
    let atlas = packer.finish();
    assert_eq!(atlas.sprites.len(), packed);
    assert!(packed >= 200);
}
