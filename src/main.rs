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
