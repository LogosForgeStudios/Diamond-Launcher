use crate::render_graph::CHUNK_OPAQUE_WGSL;
use crate::shaders::{ENTITY_WGSL, UI_BATCH_WGSL};
use crate::sky_occluder::SKY_OCCLUDER_WGSL;
use crate::tbdr::MaliG52Config;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct CameraUniformData {
    pub view_proj: [[f32; 4]; 4],
    pub camera_pos_fog: [f32; 4],
    pub sky_color: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct SectionUniformData {
    pub origin: [f32; 4],
}

pub struct Mc264GpuContext {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: MaliG52Config,
}

pub struct Mc264Pipelines {
    pub sky_occluder: wgpu::RenderPipeline,
    pub chunk_opaque: wgpu::RenderPipeline,
    pub entity: wgpu::RenderPipeline,
    pub ui_batch: wgpu::RenderPipeline,
    pub camera_bind_group_layout: wgpu::BindGroupLayout,
    pub section_bind_group_layout: wgpu::BindGroupLayout,
    pub camera_uniform_buffer: wgpu::Buffer,
    pub camera_bind_group: wgpu::BindGroup,
}

impl Mc264GpuContext {
    pub fn create_instance() -> wgpu::Instance {
        wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            ..Default::default()
        })
    }

    pub fn mali_g52_surface_config(
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> wgpu::SurfaceConfiguration {
        wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: width.max(1),
            height: height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Opaque,
            view_formats: vec![],
        }
    }

    pub fn create_transient_depth_texture(&self, width: u32, height: u32) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("mc264_reversed_z_depth"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
    }

    pub fn reversed_z_depth_stencil_state(write_enabled: bool) -> wgpu::DepthStencilState {
        wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: write_enabled,
            depth_compare: wgpu::CompareFunction::GreaterEqual,
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }
    }

    pub fn reversed_z_depth_attachment<'a>(
        depth_view: &'a wgpu::TextureView,
    ) -> wgpu::RenderPassDepthStencilAttachment<'a> {
        wgpu::RenderPassDepthStencilAttachment {
            view: depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(0.0),
                store: wgpu::StoreOp::Discard,
            }),
            stencil_ops: None,
        }
    }

    pub fn build_pipelines(&self, color_format: wgpu::TextureFormat) -> Mc264Pipelines {
        let mk_shader = |label, src: &str| {
            self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(src.into()),
            })
        };

        let sky_mod = mk_shader("sky_occluder", SKY_OCCLUDER_WGSL);
        let chunk_mod = mk_shader("chunk_opaque", CHUNK_OPAQUE_WGSL);
        let ent_mod = mk_shader("entity", ENTITY_WGSL);
        let ui_mod = mk_shader("ui_batch", UI_BATCH_WGSL);

        let camera_bind_group_layout =
            self.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("mc264_camera_bgl"),
                    entries: &[wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    }],
                });

        let section_bind_group_layout =
            self.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("mc264_section_bgl"),
                    entries: &[wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    }],
                });

        let camera_uniform_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mc264_camera_ub"),
            size: std::mem::size_of::<CameraUniformData>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let camera_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mc264_camera_bg"),
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_uniform_buffer.as_entire_binding(),
            }],
        });

        let chunk_pipeline_layout =
            self.device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("mc264_chunk_pl"),
                    bind_group_layouts: &[&camera_bind_group_layout, &section_bind_group_layout],
                    push_constant_ranges: &[],
                });

        let color_target = [Some(wgpu::ColorTargetState {
            format: color_format,
            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
            write_mask: wgpu::ColorWrites::ALL,
        })];

        let sky_occluder = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("mc264_sky_occluder_pipeline"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &sky_mod,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &sky_mod,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &color_target,
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(Self::reversed_z_depth_stencil_state(false)),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });

        let chunk_opaque = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("mc264_chunk_opaque_pipeline"),
                layout: Some(&chunk_pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &chunk_mod,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Uint32,
                                offset: 0,
                                shader_location: 0,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Uint32,
                                offset: 4,
                                shader_location: 1,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Uint32,
                                offset: 8,
                                shader_location: 2,
                            },
                        ],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &chunk_mod,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: color_format,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(Self::reversed_z_depth_stencil_state(true)),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });

        let entity = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("mc264_entity_pipeline"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &ent_mod,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: 32,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x3,
                                offset: 0,
                                shader_location: 0,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x3,
                                offset: 12,
                                shader_location: 1,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2,
                                offset: 24,
                                shader_location: 2,
                            },
                        ],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &ent_mod,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &color_target,
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: Some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(Self::reversed_z_depth_stencil_state(true)),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });

        let ui_batch = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("mc264_ui_batch_pipeline"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &ui_mod,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: 32,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2,
                                offset: 0,
                                shader_location: 0,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2,
                                offset: 8,
                                shader_location: 1,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x4,
                                offset: 16,
                                shader_location: 2,
                            },
                        ],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &ui_mod,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &color_target,
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(Self::reversed_z_depth_stencil_state(false)),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });

        Mc264Pipelines {
            sky_occluder,
            chunk_opaque,
            entity,
            ui_batch,
            camera_bind_group_layout,
            section_bind_group_layout,
            camera_uniform_buffer,
            camera_bind_group,
        }
    }
}

pub struct GpuChunkSectionBuffer {
    pub section_coord: [i32; 3],
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub section_uniform_buffer: wgpu::Buffer,
    pub section_bind_group: wgpu::BindGroup,
    pub index_count: u32,
}

impl Mc264GpuContext {
    pub fn upload_chunk_section(
        &self,
        pipelines: &Mc264Pipelines,
        section_coord: [i32; 3],
        vertices: &[crate::mesher::TierBVertex],
        indices: &[u32],
    ) -> GpuChunkSectionBuffer {
        let vbytes: &[u8] = bytemuck::cast_slice(vertices);
        let ibytes: &[u8] = bytemuck::cast_slice(indices);
        let vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mc264_chunk_vb"),
            size: vbytes.len().max(12) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mc264_chunk_ib"),
            size: ibytes.len().max(4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sec_uniform = SectionUniformData {
            origin: [
                (section_coord[0] * 16) as f32,
                (section_coord[1] * 16) as f32,
                (section_coord[2] * 16) as f32,
                0.0,
            ],
        };
        let section_uniform_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mc264_section_ub"),
            size: std::mem::size_of::<SectionUniformData>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue.write_buffer(
            &section_uniform_buffer,
            0,
            bytemuck::bytes_of(&sec_uniform),
        );
        let section_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mc264_section_bg"),
            layout: &pipelines.section_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: section_uniform_buffer.as_entire_binding(),
            }],
        });
        if !vbytes.is_empty() {
            self.queue.write_buffer(&vertex_buffer, 0, vbytes);
        }
        if !ibytes.is_empty() {
            self.queue.write_buffer(&index_buffer, 0, ibytes);
        }
        GpuChunkSectionBuffer {
            section_coord,
            vertex_buffer,
            index_buffer,
            section_uniform_buffer,
            section_bind_group,
            index_count: indices.len() as u32,
        }
    }

    pub fn encode_mali_g52_single_pass_frame(
        &self,
        pipelines: &Mc264Pipelines,
        color_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        clear_rgb: [f64; 3],
        camera: &crate::camera::CameraState,
        sections: &[GpuChunkSectionBuffer],
        frustum: &crate::culling_and_atmosphere::Frustum,
    ) -> (wgpu::CommandBuffer, u32) {
        let cam_data = CameraUniformData {
            view_proj: camera.view_proj_matrix(),
            camera_pos_fog: [
                camera.position[0] as f32,
                camera.position[1] as f32,
                camera.position[2] as f32,
                96.0,
            ],
            sky_color: [
                clear_rgb[0] as f32,
                clear_rgb[1] as f32,
                clear_rgb[2] as f32,
                1.0,
            ],
        };
        self.queue
            .write_buffer(&pipelines.camera_uniform_buffer, 0, bytemuck::bytes_of(&cam_data));

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("mc264_mali_g52_frame_encoder"),
            });
        let mut drawn_sections = 0u32;
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mc264_mali_g52_single_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: clear_rgb[0],
                            g: clear_rgb[1],
                            b: clear_rgb[2],
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(Self::reversed_z_depth_attachment(depth_view)),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&pipelines.chunk_opaque);
            pass.set_bind_group(0, &pipelines.camera_bind_group, &[]);
            for sec in sections {
                if sec.index_count == 0 {
                    continue;
                }
                let min = [
                    (sec.section_coord[0] * 16) as f32,
                    (sec.section_coord[1] * 16) as f32,
                    (sec.section_coord[2] * 16) as f32,
                ];
                let max = [min[0] + 16.0, min[1] + 16.0, min[2] + 16.0];
                if !frustum.intersects_aabb(min, max) {
                    continue;
                }
                pass.set_bind_group(1, &sec.section_bind_group, &[]);
                pass.set_vertex_buffer(0, sec.vertex_buffer.slice(..));
                pass.set_index_buffer(sec.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..sec.index_count, 0, 0..1);
                drawn_sections += 1;
            }
        }
        (encoder.finish(), drawn_sections)
    }
}

pub struct Mc264ChunkPipeline {
    pub chunk_opaque: wgpu::RenderPipeline,
    pub camera_bind_group_layout: wgpu::BindGroupLayout,
    pub section_bind_group_layout: wgpu::BindGroupLayout,
    pub camera_uniform_buffer: wgpu::Buffer,
    pub atlas_texture: wgpu::Texture,
    pub camera_bind_group: wgpu::BindGroup,
}

impl Mc264GpuContext {
    pub fn upload_block_atlas_128(&self, pipeline: &Mc264ChunkPipeline, rgba8: &[u8]) {
        if rgba8.len() < 128 * 128 * 4 {
            return;
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &pipeline.atlas_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &rgba8[..128 * 128 * 4],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(128 * 4),
                rows_per_image: Some(128),
            },
            wgpu::Extent3d {
                width: 128,
                height: 128,
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn build_chunk_pipeline(&self, color_format: wgpu::TextureFormat) -> Mc264ChunkPipeline {
        let chunk_mod = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("chunk_opaque"),
            source: wgpu::ShaderSource::Wgsl(CHUNK_OPAQUE_WGSL.into()),
        });

        let camera_bind_group_layout =
            self.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("mc264_camera_bgl"),
                    entries: &[
                        wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 1,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Texture {
                                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                                view_dimension: wgpu::TextureViewDimension::D2,
                                multisampled: false,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 2,
                            visibility: wgpu::ShaderStages::FRAGMENT,
                            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                            count: None,
                        },
                    ],
                });

        let section_bind_group_layout =
            self.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("mc264_section_bgl"),
                    entries: &[wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    }],
                });

        let camera_uniform_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mc264_camera_ub"),
            size: std::mem::size_of::<CameraUniformData>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let atlas_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("mc264_block_atlas_128"),
            size: wgpu::Extent3d {
                width: 128,
                height: 128,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let atlas_view = atlas_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let atlas_sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("mc264_atlas_nearest"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let camera_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mc264_camera_bg"),
            layout: &camera_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: camera_uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&atlas_sampler),
                },
            ],
        });

        let chunk_pipeline_layout =
            self.device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("mc264_chunk_pl"),
                    bind_group_layouts: &[&camera_bind_group_layout, &section_bind_group_layout],
                    push_constant_ranges: &[],
                });

        let chunk_opaque = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("mc264_chunk_opaque_pipeline"),
                layout: Some(&chunk_pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &chunk_mod,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Uint32,
                                offset: 0,
                                shader_location: 0,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Uint32,
                                offset: 4,
                                shader_location: 1,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Uint32,
                                offset: 8,
                                shader_location: 2,
                            },
                        ],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &chunk_mod,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: color_format,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(Self::reversed_z_depth_stencil_state(true)),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });

        Mc264ChunkPipeline {
            chunk_opaque,
            camera_bind_group_layout,
            section_bind_group_layout,
            camera_uniform_buffer,
            atlas_texture,
            camera_bind_group,
        }
    }

    pub fn upload_chunk_section_for(
        &self,
        section_bind_group_layout: &wgpu::BindGroupLayout,
        section_coord: [i32; 3],
        vertices: &[crate::mesher::TierBVertex],
        indices: &[u32],
    ) -> GpuChunkSectionBuffer {
        let vbytes: &[u8] = bytemuck::cast_slice(vertices);
        let ibytes: &[u8] = bytemuck::cast_slice(indices);
        let vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mc264_chunk_vb"),
            size: vbytes.len().max(12) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mc264_chunk_ib"),
            size: ibytes.len().max(4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sec_uniform = SectionUniformData {
            origin: [
                (section_coord[0] * 16) as f32,
                (section_coord[1] * 16) as f32,
                (section_coord[2] * 16) as f32,
                0.0,
            ],
        };
        let section_uniform_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mc264_section_ub"),
            size: std::mem::size_of::<SectionUniformData>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue.write_buffer(
            &section_uniform_buffer,
            0,
            bytemuck::bytes_of(&sec_uniform),
        );
        let section_bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mc264_section_bg"),
            layout: section_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: section_uniform_buffer.as_entire_binding(),
            }],
        });
        if !vbytes.is_empty() {
            self.queue.write_buffer(&vertex_buffer, 0, vbytes);
        }
        if !ibytes.is_empty() {
            self.queue.write_buffer(&index_buffer, 0, ibytes);
        }
        GpuChunkSectionBuffer {
            section_coord,
            vertex_buffer,
            index_buffer,
            section_uniform_buffer,
            section_bind_group,
            index_count: indices.len() as u32,
        }
    }

    pub fn encode_chunk_frame(
        &self,
        pipeline: &Mc264ChunkPipeline,
        color_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        clear_rgb: [f64; 3],
        camera: &crate::camera::CameraState,
        sections: &[GpuChunkSectionBuffer],
        frustum: &crate::culling_and_atmosphere::Frustum,
    ) -> (wgpu::CommandBuffer, u32) {
        let cam_data = CameraUniformData {
            view_proj: camera.view_proj_matrix(),
            camera_pos_fog: [
                camera.position[0] as f32,
                camera.position[1] as f32,
                camera.position[2] as f32,
                84.0,
            ],
            sky_color: [
                clear_rgb[0] as f32,
                clear_rgb[1] as f32,
                clear_rgb[2] as f32,
                1.0,
            ],
        };
        self.queue.write_buffer(
            &pipeline.camera_uniform_buffer,
            0,
            bytemuck::bytes_of(&cam_data),
        );

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("mc264_mali_g52_frame_encoder"),
            });
        let mut drawn_sections = 0u32;
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mc264_mali_g52_single_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: clear_rgb[0],
                            g: clear_rgb[1],
                            b: clear_rgb[2],
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(Self::reversed_z_depth_attachment(depth_view)),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&pipeline.chunk_opaque);
            pass.set_bind_group(0, &pipeline.camera_bind_group, &[]);
            for sec in sections {
                if sec.index_count == 0 {
                    continue;
                }
                let min = [
                    (sec.section_coord[0] * 16) as f32,
                    (sec.section_coord[1] * 16) as f32,
                    (sec.section_coord[2] * 16) as f32,
                ];
                let max = [min[0] + 16.0, min[1] + 16.0, min[2] + 16.0];
                if !frustum.intersects_aabb(min, max) {
                    continue;
                }
                pass.set_bind_group(1, &sec.section_bind_group, &[]);
                pass.set_vertex_buffer(0, sec.vertex_buffer.slice(..));
                pass.set_index_buffer(sec.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..sec.index_count, 0, 0..1);
                drawn_sections += 1;
            }
        }
        (encoder.finish(), drawn_sections)
    }
}
