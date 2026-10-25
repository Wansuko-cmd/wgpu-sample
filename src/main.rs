use wgpu::util::DeviceExt;

fn main() {
    pollster::block_on(run());
}

const SIZE_BYTES: usize = std::mem::size_of::<f32>();

async fn run() {
    let (device, queue) = create_device().await;

    // 演算対象
    let x = [1f32, 2f32, 3f32, 4f32, 5f32, 6f32];
    let e = 1e-6f32;

    // 演算対象配列を格納するバッファ
    let x_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("x_buf"),
        contents: bytemuck::cast_slice(&x),
        usage: wgpu::BufferUsages::STORAGE,
    });
    // 結果を書き込む先のバッファ
    let y_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("y_buf"),
        size: (x.len() * SIZE_BYTES) as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    // 引数を渡すためのバッファ
    let e_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("e_buf"),
        contents: bytemuck::bytes_of(&[e]),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    // 結果をCPUに戻すためのバッファ
    let result_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("result_buf"),
        size: (x.len() * SIZE_BYTES) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    // GPUに伝える命令を用意
    let (pipeline, bind_group) = create_pipeline(&device, &x_buf, &y_buf, &e_buf);

    // 命令をEncoderに詰め込む
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("encoder"),
    });
    {
        let mut compute_pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("compute_pass"),
            timestamp_writes: None,
        });
        compute_pass.set_pipeline(&pipeline);
        compute_pass.set_bind_group(0, &bind_group, &[]);

        compute_pass.dispatch_workgroups((x.len() as u32).div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(
        &y_buf,
        0,
        &result_buf,
        0,
        (x.len() * SIZE_BYTES) as u64,
    );

    // Queueにencoderを送り込む
    queue.submit(Some(encoder.finish()));

    // 結果をCPU上のメモリに書き出し
    result_buf.map_async(wgpu::MapMode::Read, .., |r| r.unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

    // 結果を画面に表示
    let result: Vec<f32> = bytemuck::cast_slice(&result_buf.get_mapped_range(..).unwrap()).to_vec();
    println!("{:?}", result);
}

async fn create_device() -> (wgpu::Device, wgpu::Queue) {
    let instance = wgpu::Instance::default();
    // 物理デバイス取得
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        })
        .await
        .unwrap();

    // 論理デバイスとキュー取得
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("create_device"),
            required_features: wgpu::Features::default(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            required_limits: wgpu::Limits::defaults(),
            memory_hints: Default::default(),
            trace: wgpu::Trace::Off,
        })
        .await
        .unwrap();

    return (device, queue);
}

fn create_pipeline(
    device: &wgpu::Device,
    x_buf: &wgpu::Buffer,
    y_buf: &wgpu::Buffer,
    e_buf: &wgpu::Buffer,
) -> (wgpu::ComputePipeline, wgpu::BindGroup) {
    // シェーダーのインスタンス化
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("log.wgsl").into()),
    });

    // グループの入力の定義
    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("bind_group_layout"),
        entries: &[
            // 入力
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            // 出力
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            // 引数
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bind_group"),
        layout: &bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: x_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: y_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: e_buf.as_entire_binding(),
            },
        ],
    });

    // パイプラインの入力の定義
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("pipeline_layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        immediate_size: 0,
    });

    // パイプラインのインスタンス生成
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("ln_d1"),
        compilation_options: Default::default(),
        cache: None,
    });

    (pipeline, bind_group)
}
