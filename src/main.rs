fn main() {
    pollster::block_on(run());
}

async fn run() {
    let (device, queue) = create_device().await;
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
