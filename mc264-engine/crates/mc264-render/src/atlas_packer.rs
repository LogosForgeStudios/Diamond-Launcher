use hashbrown::HashMap;
use mc264_assets::DecodedTexture;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtlasAllocation {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
}

pub struct PackedAtlas {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
    pub sprites: HashMap<String, AtlasAllocation>,
}

pub struct SkylineAtlasPacker {
    width: u32,
    height: u32,
    gutter: u32,
    cursor_x: u32,
    cursor_y: u32,
    row_height: u32,
    rgba8: Vec<u8>,
    sprites: HashMap<String, AtlasAllocation>,
}

impl SkylineAtlasPacker {
    pub fn new(width: u32, height: u32, gutter: u32) -> Self {
        Self {
            width,
            height,
            gutter,
            cursor_x: 0,
            cursor_y: 0,
            row_height: 0,
            rgba8: vec![0u8; (width as usize) * (height as usize) * 4],
            sprites: HashMap::new(),
        }
    }

    pub fn insert(&mut self, name: impl Into<String>, tex: &DecodedTexture) -> Option<AtlasAllocation> {
        let cell_w = tex.width + self.gutter * 2;
        let cell_h = tex.height + self.gutter * 2;
        if cell_w > self.width || cell_h > self.height {
            return None;
        }
        if self.cursor_x + cell_w > self.width {
            self.cursor_x = 0;
            self.cursor_y += self.row_height;
            self.row_height = 0;
        }
        if self.cursor_y + cell_h > self.height {
            return None;
        }

        let dst_x = self.cursor_x + self.gutter;
        let dst_y = self.cursor_y + self.gutter;
        self.blit_with_edge_gutter(dst_x, dst_y, tex);

        self.cursor_x += cell_w;
        self.row_height = self.row_height.max(cell_h);

        let inv_w = 1.0 / (self.width as f32);
        let inv_h = 1.0 / (self.height as f32);
        let alloc = AtlasAllocation {
            x: dst_x,
            y: dst_y,
            width: tex.width,
            height: tex.height,
            u0: (dst_x as f32) * inv_w,
            v0: (dst_y as f32) * inv_h,
            u1: ((dst_x + tex.width) as f32) * inv_w,
            v1: ((dst_y + tex.height) as f32) * inv_h,
        };
        self.sprites.insert(name.into(), alloc);
        Some(alloc)
    }

    fn blit_with_edge_gutter(&mut self, dst_x: u32, dst_y: u32, tex: &DecodedTexture) {
        let g = self.gutter as i32;
        let tw = tex.width as i32;
        let th = tex.height as i32;
        for sy in -g..(th + g) {
            let clamped_y = sy.clamp(0, th - 1) as u32;
            let py = (dst_y as i32 + sy) as u32;
            for sx in -g..(tw + g) {
                let clamped_x = sx.clamp(0, tw - 1) as u32;
                let px = (dst_x as i32 + sx) as u32;
                let src_idx = ((clamped_y * tex.width + clamped_x) * 4) as usize;
                let dst_idx = ((py * self.width + px) * 4) as usize;
                self.rgba8[dst_idx..dst_idx + 4].copy_from_slice(&tex.rgba8[src_idx..src_idx + 4]);
            }
        }
    }

    pub fn finish(self) -> PackedAtlas {
        PackedAtlas {
            width: self.width,
            height: self.height,
            rgba8: self.rgba8,
            sprites: self.sprites,
        }
    }
}
