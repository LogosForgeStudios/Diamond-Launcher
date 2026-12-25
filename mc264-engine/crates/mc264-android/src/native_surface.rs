use mc264_render::camera::CameraState;
use mc264_render::mesher::{SectionSnapshot, mesh_section_tier_b};
use mc264_render::tbdr::MaliG52Config;
use mc264_render::wgpu_backend::{GpuChunkSectionBuffer, Mc264ChunkPipeline, Mc264GpuContext};
use mc264_world::Chunk;
use raw_window_handle::{
    AndroidDisplayHandle, AndroidNdkWindowHandle, DisplayHandle, HandleError, HasDisplayHandle,
    HasWindowHandle, RawDisplayHandle, RawWindowHandle, WindowHandle,
};
use std::ffi::c_void;
use std::ptr::NonNull;

pub struct AndroidNativeWindowHandle {
    pub ptr: NonNull<c_void>,
}

unsafe impl Send for AndroidNativeWindowHandle {}
unsafe impl Sync for AndroidNativeWindowHandle {}

impl HasWindowHandle for AndroidNativeWindowHandle {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let handle = AndroidNdkWindowHandle::new(self.ptr);
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::AndroidNdk(handle)) })
    }
}

impl HasDisplayHandle for AndroidNativeWindowHandle {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        let handle = AndroidDisplayHandle::new();
        Ok(unsafe { DisplayHandle::borrow_raw(RawDisplayHandle::Android(handle)) })
    }
}

pub struct Mc264SurfaceRenderer {
    pub gpu: Mc264GpuContext,
    pub surface: wgpu::Surface<'static>,
    pub surface_config: wgpu::SurfaceConfiguration,
    pub depth_texture: wgpu::Texture,
    pub depth_view: wgpu::TextureView,
    pub pipeline: Mc264ChunkPipeline,
    pub sections: Vec<GpuChunkSectionBuffer>,
    pub adapter_name: String,
}

impl Mc264SurfaceRenderer {
    /// Creates a Mali-G52-tuned Vulkan `wgpu::Surface` bound to an Android `ANativeWindow*`.
    ///
    /// # Safety
    /// `native_window_ptr` must be a valid `ANativeWindow*` that outlives `Mc264SurfaceRenderer`.
    pub unsafe fn from_native_window(
        native_window_ptr: NonNull<c_void>,
        width: u32,
        height: u32,
    ) -> Result<Self, String> {
        let instance = Mc264GpuContext::create_instance();
        let target = wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: RawDisplayHandle::Android(AndroidDisplayHandle::new()),
            raw_window_handle: RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(
                native_window_ptr,
            )),
        };
        let surface = unsafe { instance.create_surface_unsafe(target) }
            .map_err(|e| format!("create_surface_unsafe failed: {e}"))?;

        let adapter = block_on_once(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .ok_or_else(|| "no compatible Vulkan adapter found".to_string())?;

        let adapter_name = adapter.get_info().name;
        let limits = wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits());

        let (device, queue) = block_on_once(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("mc264_mali_g52_device"),
                required_features: wgpu::Features::empty(),
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::MemoryUsage,
            },
            None,
        ))
        .map_err(|e| format!("request_device failed: {e}"))?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .or_else(|| caps.formats.first().copied())
            .ok_or_else(|| "surface reported zero supported formats".to_string())?;

        let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Fifo) {
            wgpu::PresentMode::Fifo
        } else {
            caps.present_modes
                .first()
                .copied()
                .unwrap_or(wgpu::PresentMode::Fifo)
        };

        let alpha_mode = if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) {
            wgpu::CompositeAlphaMode::Opaque
        } else if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::Inherit) {
            wgpu::CompositeAlphaMode::Inherit
        } else {
            caps.alpha_modes
                .first()
                .copied()
                .unwrap_or(wgpu::CompositeAlphaMode::Auto)
        };

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: width.max(1),
            height: height.max(1),
            present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
        };
        surface.configure(&device, &surface_config);

        let gpu = Mc264GpuContext {
            instance,
            adapter,
            device,
            queue,
            config: MaliG52Config::HELIO_G85_DEFAULT,
        };
        let depth_texture =
            gpu.create_transient_depth_texture(surface_config.width, surface_config.height);
        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let pipeline = gpu.build_chunk_pipeline(format);

        Ok(Self {
            gpu,
            surface,
            surface_config,
            depth_texture,
            depth_view,
            pipeline,
            sections: Vec::new(),
            adapter_name,
        })
    }

    pub fn upload_atlas(&self, rgba8: &[u8]) {
        self.gpu.upload_block_atlas_128(&self.pipeline, rgba8);
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.surface_config.width = width.max(1);
        self.surface_config.height = height.max(1);
        self.surface.configure(&self.gpu.device, &self.surface_config);
        self.depth_texture = self
            .gpu
            .create_transient_depth_texture(self.surface_config.width, self.surface_config.height);
        self.depth_view = self
            .depth_texture
            .create_view(&wgpu::TextureViewDescriptor::default());
    }

    pub fn rebuild_meshes(&mut self, chunks: &[Chunk]) {
        self.sections.clear();
        let lookup = |wx: i32, wy: i32, wz: i32| -> u16 {
            let cx = wx.div_euclid(16);
            let cz = wz.div_euclid(16);
            let lx = wx.rem_euclid(16) as usize;
            let lz = wz.rem_euclid(16) as usize;
            for c in chunks {
                if c.x == cx && c.z == cz {
                    return c.get_block(lx, wy, lz) as u16;
                }
            }
            0
        };

        for chunk in chunks {
            for (sec_idx, sec) in chunk.sections.iter().enumerate() {
                if sec.has_only_air() {
                    continue;
                }
                let sec_y = chunk.min_section_y + sec_idx as i32;
                if !(0..=10).contains(&sec_y) {
                    continue;
                }
                let base_x = chunk.x * 16;
                let base_y = sec_y * 16;
                let base_z = chunk.z * 16;

                let mut snap = SectionSnapshot::new();
                for ly in -1..=16i32 {
                    for lz in -1..=16i32 {
                        for lx in -1..=16i32 {
                            let b = if (0..16).contains(&lx)
                                && (0..16).contains(&ly)
                                && (0..16).contains(&lz)
                            {
                                *sec.states.get(lx as usize, ly as usize, lz as usize) as u16
                            } else {
                                lookup(base_x + lx, base_y + ly, base_z + lz)
                            };
                            if b != 0 {
                                snap.set(lx, ly, lz, b);
                            }
                        }
                    }
                }

                let (verts, indices) = mesh_section_tier_b(&snap);
                if !indices.is_empty() {
                    let gpu_sec = self.gpu.upload_chunk_section_for(
                        &self.pipeline.section_bind_group_layout,
                        [chunk.x, sec_y, chunk.z],
                        &verts,
                        &indices,
                    );
                    self.sections.push(gpu_sec);
                }
            }
        }
    }

    pub fn render_frame(
        &mut self,
        camera: &CameraState,
        clear_rgb: [f64; 3],
    ) -> Result<u32, String> {
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.gpu.device, &self.surface_config);
                return Ok(0);
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(0),
            Err(e) => return Err(format!("surface error: {e}")),
        };
        let color_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let frustum = camera.extract_frustum();
        let (cmd, drawn) = self.gpu.encode_chunk_frame(
            &self.pipeline,
            &color_view,
            &self.depth_view,
            clear_rgb,
            camera,
            &self.sections,
            &frustum,
        );
        self.gpu.queue.submit(std::iter::once(cmd));
        frame.present();
        Ok(drawn)
    }
}

fn block_on_once<F: std::future::Future>(fut: F) -> F::Output {
    use std::pin::pin;
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

    fn noop(_: *const ()) {}
    fn clone(p: *const ()) -> RawWaker {
        RawWaker::new(p, &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut fut = pin!(fut);
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}
