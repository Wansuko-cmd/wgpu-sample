struct Params {
    e: f32,
};

@group(0) @binding(0) var<storage, read> x: array<f32>;
@group(0) @binding(1) var<storage, read_write> result: array<f32>;
@group(0) @binding(2) var<uniform> params: Params;

@compute @workgroup_size(64, 1)
fn ln_d1(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) num_groups: vec3<u32>) {
    let index = id.y * num_groups.x * 64 + id.x;
    if (index >= arrayLength(&x)) {
        return;
    }

    let e = params.e;
    result[index] = log(x[index] + e);
}
